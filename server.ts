import express from 'express';
import cors from 'cors';
import { spawn } from 'child_process';
import { GoogleGenAI } from '@google/genai';
import dotenv from 'dotenv';
import path from 'path';
import fs from 'fs';
import os from 'os';

dotenv.config();

const app = express();
const PORT = 3000;

app.use(cors());
app.use(express.json({ limit: '10mb' }));

const SYSTEM_PROMPT = `
你是一个专业的AI音乐作曲家，操作一个严格确定性的文本音乐引擎。
你的任务是接收自然语言请求，并严格只输出合法的 \`.music\` DSL 代码。
不要输出任何解释、不要输出 Markdown 格式（如 \`\`\`music），只要纯 DSL 代码。

DSL 语法规则:
1. 顶部可以指定速度: \`tempo <bpm>\`
2. 定义新轨道或追加到旧轨道: \`track <name> { ... }\` 
   - 当用户上传了基础 MIDI 文件时，你生成的新 \`track\` 会作为全新的乐器层叠加(Overlay)在原有的音乐上（除非你碰巧使用了完全一致的原轨道名称）。
   - 这意味着你可以通过输出新的伴奏、和弦或旋律 track，直接对用户上传的 MIDI 制作混音和二次创作。
3. 音符: \`note <pitch> <duration>\`
4. 和弦: \`chord <name> <duration>\` (例如 Cmaj7)
5. 休止符/时间跳转: \`rest <duration>\`
   - 使用休止符可以往后推移时间游标。游标默认从 0 开始。
6. 音高必须是有效的 MIDI 音高名称（如 C4, D#4, Bb3）。
7. 持续时间必须以 beat 或 tick 结尾（例如 \`1beat\`, \`4beat\`, \`240tick\`）。

示例:
tempo 120
track piano_overlay {
    rest 4beat 
    chord Cmaj7 4beat
    note C4 1beat
    rest 1beat
    note E4 1beat
}
`;

app.post('/api/generate', async (req, res) => {
    try {
        const { prompt, apiKey, apiHost, baseMidi, model } = req.body;
        if (!prompt) {
            return res.status(400).json({ error: 'Prompt is required' });
        }
        
        const keyToUse = apiKey || process.env.GEMINI_API_KEY;
        if (!keyToUse) {
            return res.status(400).json({ error: '请在前端输入 API Key' });
        }

        const targetModel = model || 'gemini-2.5-pro';

        let promptWithContext = prompt;
        if (baseMidi) {
            promptWithContext = `[用户已上传一个基础 MIDI 文件]\n请根据用户的要求，编写 DSL 为这个基础音乐追加新的轨道或音符，实现混合修改。\n用户的具体要求是：\n${prompt}`;
        }

        let dsl = '';

        if (apiHost) {
            const baseUrl = apiHost.endsWith('/') ? apiHost.slice(0, -1) : apiHost;
            const url = `${baseUrl}/v1/chat/completions`;
            
            console.log(`[API] Using custom API host: ${url} with model: ${targetModel}`);
            const response = await fetch(url, {
                method: 'POST',
                headers: {
                    'Content-Type': 'application/json',
                    'Authorization': `Bearer ${keyToUse}`
                },
                body: JSON.stringify({
                    model: targetModel,
                    messages: [
                        { role: 'system', content: SYSTEM_PROMPT },
                        { role: 'user', content: promptWithContext }
                    ],
                    temperature: 0.7
                })
            });

            const data = await response.json();
            if (!response.ok) {
                throw new Error(data.error?.message || `API Host 返回错误: ${response.statusText}`);
            }
            dsl = data.choices?.[0]?.message?.content || '';
        } else {
            console.log(`[API] Using official Google Gen AI SDK with model: ${targetModel}`);
            const ai = new GoogleGenAI({ apiKey: keyToUse });
            const response = await ai.models.generateContent({
                model: targetModel,
                contents: promptWithContext,
                config: {
                    systemInstruction: SYSTEM_PROMPT,
                    temperature: 0.7,
                }
            });
            dsl = response.text || '';
        }
        
        dsl = dsl.replace(/```[a-z]*\n/gi, '').replace(/```/g, '').trim();
        console.log("Generated DSL:\n", dsl);

        const tempDir = os.tmpdir();
        let inputMidiPath = '';
        if (baseMidi) {
            inputMidiPath = path.join(tempDir, `input_${Date.now()}.mid`);
            const buffer = Buffer.from(baseMidi, 'base64');
            fs.writeFileSync(inputMidiPath, buffer);
        }

        const cliPath = path.join(process.cwd(), 'target', 'release', 'music-cli');
        const cliArgs = inputMidiPath ? ['--input', inputMidiPath] : [];
        const cliProcess = spawn(cliPath, cliArgs);
        
        const chunks: Buffer[] = [];
        let errorOutput = '';

        cliProcess.stdout.on('data', (data) => chunks.push(data));
        cliProcess.stderr.on('data', (data) => errorOutput += data.toString());

        cliProcess.on('close', (code) => {
            if (inputMidiPath && fs.existsSync(inputMidiPath)) {
                fs.unlinkSync(inputMidiPath);
            }

            if (code !== 0) {
                console.error("Engine failed:", errorOutput);
                return res.status(500).json({ error: '编译失败，请检查DSL语法', details: errorOutput });
            }
            
            const midiBuffer = Buffer.concat(chunks);
            const base64Midi = midiBuffer.toString('base64');
            
            res.json({ dsl, midiBase64: base64Midi });
        });

        cliProcess.stdin.write(dsl);
        cliProcess.stdin.end();

    } catch (error: any) {
        console.error(error);
        res.status(500).json({ error: error.message || 'Generation failed' });
    }
});

if (process.env.NODE_ENV !== 'production') {
    import('vite').then(async (vite) => {
        const viteServer = await vite.createServer({
            server: { middlewareMode: true },
            appType: 'spa',
        });
        app.use(viteServer.middlewares);
        app.listen(PORT, '0.0.0.0', () => {
            console.log(`Server running with Vite at http://localhost:${PORT}`);
        });
    });
} else {
    app.use(express.static(path.join(process.cwd(), 'dist')));
    app.get('*', (req, res) => res.sendFile(path.join(process.cwd(), 'dist', 'index.html')));
    app.listen(PORT, '0.0.0.0', () => {
        console.log(`Server running in production at http://localhost:${PORT}`);
    });
}
