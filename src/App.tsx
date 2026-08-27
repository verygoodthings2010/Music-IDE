import React, { useState, useRef, useEffect } from 'react';
import { Play, FileCode2, Loader2, Download, Music, Key, Upload, FileAudio, Server, Box, RefreshCw } from 'lucide-react';
import { motion } from 'motion/react';

export default function App() {
  const [apiKey, setApiKey] = useState('');
  const [apiHost, setApiHost] = useState('');
  const [modelName, setModelName] = useState('gemini-2.5-pro');
  const [availableModels, setAvailableModels] = useState<string[]>([]);
  const [loadingModels, setLoadingModels] = useState(false);
  
  const [prompt, setPrompt] = useState('写一段悲伤的C小调爵士钢琴前奏');
  const [loading, setLoading] = useState(false);
  const [dsl, setDsl] = useState<string | null>(null);
  const [midiBase64, setMidiBase64] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [baseMidi, setBaseMidi] = useState<string | null>(null);
  const [baseMidiName, setBaseMidiName] = useState<string | null>(null);
  const fileInputRef = useRef<HTMLInputElement>(null);

  useEffect(() => {
    const savedKey = localStorage.getItem('music_api_key');
    const savedHost = localStorage.getItem('music_api_host');
    const savedModel = localStorage.getItem('music_api_model');
    if (savedKey) setApiKey(savedKey);
    if (savedHost) setApiHost(savedHost);
    if (savedModel) setModelName(savedModel);
  }, []);

  const fetchModels = async () => {
    if (!apiHost || !apiKey) {
      alert('请先填写 API Key 和 API Host');
      return;
    }
    setLoadingModels(true);
    try {
      const baseUrl = apiHost.endsWith('/') ? apiHost.slice(0, -1) : apiHost;
      const res = await fetch(`${baseUrl}/v1/models`, {
        headers: { 'Authorization': `Bearer ${apiKey}` }
      });
      const data = await res.json();
      if (data.data && Array.isArray(data.data)) {
        const models = data.data.map((m: any) => m.id);
        setAvailableModels(models);
        if (models.length > 0 && !models.includes(modelName)) {
            setModelName(models[0]);
        }
      } else {
        alert('获取模型失败，请检查 Host 和 Key。');
      }
    } catch (e: any) {
      alert('请求模型列表失败: ' + e.message);
    } finally {
      setLoadingModels(false);
    }
  };

  const handleFileUpload = (e: React.ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    if (!file) return;

    const reader = new FileReader();
    reader.onload = (event) => {
      const base64 = event.target?.result?.toString().split(',')[1];
      if (base64) {
        setBaseMidi(base64);
        setBaseMidiName(file.name);
      }
    };
    reader.readAsDataURL(file);
  };

  const generateMusic = async () => {
    setLoading(true);
    setError(null);
    setDsl(null);
    setMidiBase64(null);

    localStorage.setItem('music_api_key', apiKey);
    localStorage.setItem('music_api_host', apiHost);
    localStorage.setItem('music_api_model', modelName);

    try {
      const res = await fetch('/api/generate', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({ prompt, apiKey, apiHost, baseMidi, model: modelName }),
      });

      const data = await res.json();
      
      if (!res.ok) {
        throw new Error(data.error + (data.details ? `\n${data.details}` : ''));
      }

      setDsl(data.dsl);
      setMidiBase64(data.midiBase64);
    } catch (err: any) {
      setError(err.message);
    } finally {
      setLoading(false);
    }
  };

  const handleDownload = () => {
    if (!midiBase64) return;
    const link = document.createElement('a');
    link.href = `data:audio/midi;base64,${midiBase64}`;
    link.download = 'ai_generated_output.mid';
    document.body.appendChild(link);
    link.click();
    document.body.removeChild(link);
  };

  return (
    <div className="min-h-screen bg-neutral-50 text-neutral-900 p-8 font-sans">
      <div className="max-w-4xl mx-auto space-y-8">
        <header className="text-center space-y-4">
          <div className="inline-flex items-center justify-center p-3 bg-neutral-900 text-white rounded-2xl mb-4 shadow-sm">
            <Music className="w-8 h-8" />
          </div>
          <h1 className="text-4xl font-semibold tracking-tight">AI 音乐生成引擎</h1>
          <p className="text-neutral-500 max-w-xl mx-auto text-lg leading-relaxed">
            支持标准 OpenAI 代理接口，一键叠加、修改您的 MIDI 音乐。
          </p>
        </header>

        {/* API Configuration */}
        <div className="bg-white p-6 rounded-3xl shadow-sm border border-neutral-200/60 space-y-5">
          <h2 className="text-lg font-semibold flex items-center gap-2 mb-4 border-b pb-2">
            <Server className="w-5 h-5 text-neutral-500" />
            API 设置
          </h2>
          
          <div className="grid md:grid-cols-2 gap-4">
            <div>
              <label className="flex items-center gap-2 text-sm font-medium text-neutral-700 mb-2">
                <Key className="w-4 h-4" /> API Key
              </label>
              <input
                type="password"
                value={apiKey}
                onChange={(e) => setApiKey(e.target.value)}
                placeholder="••••••••••••••••••••"
                className="w-full p-3 bg-neutral-50 border border-neutral-200 rounded-xl focus:ring-2 focus:ring-neutral-900 focus:border-transparent outline-none transition-all font-mono"
              />
            </div>

            <div>
              <label className="flex items-center gap-2 text-sm font-medium text-neutral-700 mb-2">
                <Server className="w-4 h-4" /> API Host (可选，用于代理节点)
              </label>
              <input
                type="text"
                value={apiHost}
                onChange={(e) => setApiHost(e.target.value)}
                placeholder="例如: https://your-proxy-domain.com"
                className="w-full p-3 bg-neutral-50 border border-neutral-200 rounded-xl focus:ring-2 focus:ring-neutral-900 focus:border-transparent outline-none transition-all font-mono"
              />
            </div>
          </div>

          <div>
            <label className="flex items-center justify-between text-sm font-medium text-neutral-700 mb-2">
              <span className="flex items-center gap-2">
                <Box className="w-4 h-4" /> 模型 (Model)
              </span>
              {apiHost && (
                <button 
                  onClick={fetchModels} 
                  disabled={loadingModels} 
                  className="text-xs text-blue-600 hover:text-blue-800 flex items-center gap-1 font-semibold transition-colors"
                >
                  <RefreshCw className={`w-3 h-3 ${loadingModels ? 'animate-spin' : ''}`} /> 
                  获取可用模型列表
                </button>
              )}
            </label>
            
            {availableModels.length > 0 ? (
              <select
                value={modelName}
                onChange={(e) => setModelName(e.target.value)}
                className="w-full p-3 bg-neutral-50 border border-neutral-200 rounded-xl focus:ring-2 focus:ring-neutral-900 focus:border-transparent outline-none transition-all font-mono"
              >
                {availableModels.map(m => (
                  <option key={m} value={m}>{m}</option>
                ))}
              </select>
            ) : (
              <input
                type="text"
                value={modelName}
                onChange={(e) => setModelName(e.target.value)}
                placeholder="例如: gemini-2.5-pro, gpt-4o, claude-3-5-sonnet-20240620"
                className="w-full p-3 bg-neutral-50 border border-neutral-200 rounded-xl focus:ring-2 focus:ring-neutral-900 focus:border-transparent outline-none transition-all font-mono"
              />
            )}
          </div>
        </div>

        <div className="bg-white p-6 rounded-3xl shadow-sm border border-neutral-200/60 space-y-6">
          
          {/* File Upload Section */}
          <div>
            <label className="flex items-center gap-2 text-sm font-medium text-neutral-700 mb-2">
              <Upload className="w-4 h-4" /> 基础 MIDI 文件 (可选)
            </label>
            <div className="flex flex-col sm:flex-row sm:items-center gap-4">
              <input
                type="file"
                accept=".mid,.midi"
                ref={fileInputRef}
                className="hidden"
                onChange={handleFileUpload}
              />
              <button
                onClick={() => fileInputRef.current?.click()}
                className="px-4 py-2 bg-neutral-100 hover:bg-neutral-200 text-neutral-700 rounded-lg text-sm font-medium transition-colors border border-neutral-200 shadow-sm whitespace-nowrap"
              >
                选择 .mid 文件
              </button>
              {baseMidiName && (
                <div className="flex items-center gap-2 text-sm text-emerald-700 bg-emerald-50 px-3 py-2 rounded-lg border border-emerald-200 truncate max-w-full">
                  <FileAudio className="w-4 h-4 shrink-0" />
                  <span className="truncate">{baseMidiName}</span>
                  <button 
                    onClick={() => { setBaseMidi(null); setBaseMidiName(null); if(fileInputRef.current) fileInputRef.current.value=''; }}
                    className="ml-2 text-emerald-800 hover:text-emerald-950 font-bold p-1 hover:bg-emerald-200 rounded-md transition-colors shrink-0"
                  >
                    ×
                  </button>
                </div>
              )}
            </div>
            <p className="text-xs text-neutral-400 mt-3">如果您上传了基础 MIDI，AI 会在此基础上生成新的混音或和弦轨道叠加进去。</p>
          </div>

          {/* Prompt Section */}
          <div>
            <label className="block text-sm font-medium text-neutral-700 mb-2">音乐咒语 (Prompt)</label>
            <textarea 
              value={prompt}
              onChange={(e) => setPrompt(e.target.value)}
              className="w-full h-32 p-4 bg-neutral-50 border border-neutral-200 rounded-2xl focus:ring-2 focus:ring-neutral-900 focus:border-transparent transition-all outline-none resize-none text-neutral-800"
              placeholder="描述您想要的音乐，或者对现有MIDI的修改指令..."
            />
          </div>
          
          <div className="flex justify-end">
            <button 
              onClick={generateMusic}
              disabled={loading || !prompt.trim()}
              className="flex items-center gap-2 bg-neutral-900 text-white px-6 py-3 rounded-xl font-medium hover:bg-neutral-800 transition-colors disabled:opacity-50 disabled:cursor-not-allowed shadow-md"
            >
              {loading ? (
                <>
                  <Loader2 className="w-5 h-5 animate-spin" />
                  处理中...
                </>
              ) : (
                <>
                  <Play className="w-5 h-5" />
                  开始编译
                </>
              )}
            </button>
          </div>
        </div>

        {error && (
          <motion.div initial={{ opacity: 0, y: 10 }} animate={{ opacity: 1, y: 0 }} className="p-4 bg-red-50 text-red-700 rounded-2xl border border-red-100 whitespace-pre-wrap font-mono text-sm shadow-sm">
            {error}
          </motion.div>
        )}

        {(dsl || midiBase64) && (
          <motion.div initial={{ opacity: 0, y: 20 }} animate={{ opacity: 1, y: 0 }} className="grid md:grid-cols-2 gap-6">
            
            {dsl && (
              <div className="bg-neutral-900 rounded-3xl p-6 shadow-xl border border-neutral-800 overflow-hidden flex flex-col">
                <div className="flex items-center gap-2 text-neutral-400 mb-4 border-b border-neutral-800 pb-4">
                  <FileCode2 className="w-5 h-5" />
                  <h3 className="font-medium text-sm tracking-wide uppercase">.music DSL 源代码</h3>
                </div>
                <pre className="text-emerald-400 font-mono text-sm overflow-x-auto p-4 bg-neutral-950 rounded-xl flex-grow">
                  <code>{dsl}</code>
                </pre>
              </div>
            )}

            {midiBase64 && (
              <div className="bg-white rounded-3xl p-6 shadow-sm border border-neutral-200 flex flex-col justify-center items-center text-center space-y-6">
                <div className="w-20 h-20 bg-blue-50 rounded-full flex items-center justify-center shadow-inner">
                  <Music className="w-10 h-10 text-blue-600" />
                </div>
                <div className="space-y-2">
                  <h3 className="text-xl font-semibold">生成成功</h3>
                  <p className="text-neutral-500 max-w-xs text-sm">
                    底层引擎已成功合并编译了 AI 的修改指令，并导出了全新的 MIDI 文件。
                  </p>
                </div>
                
                <button 
                  onClick={handleDownload}
                  className="flex items-center gap-2 bg-blue-600 text-white px-8 py-3 rounded-xl font-medium hover:bg-blue-700 transition-all shadow-md hover:shadow-lg hover:-translate-y-0.5"
                >
                  <Download className="w-5 h-5" />
                  下载 .mid
                </button>
              </div>
            )}

          </motion.div>
        )}

      </div>
    </div>
  );
}
