import { useState, useEffect, ReactNode } from 'react';
import { Archive, Download, Settings, FileArchive, FolderOpen, X, Loader2 } from 'lucide-react';
import { open, save } from '@tauri-apps/plugin-dialog';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { Toaster, toast } from 'sonner';
import { cn } from './lib/utils';
import { translations } from './lib/locales';

interface ProgressPayload {
  current: number;
  total: number;
  message: string;
}

interface DragDropPayload {
  paths: string[];
}

type Language = 'en' | 'zh';
type Theme = 'system' | 'light' | 'dark';

function App() {
  const [activeTab, setActiveTab] = useState<'archive' | 'extract' | 'settings'>('archive');
  const [files, setFiles] = useState<string[]>([]);
  const [extractArchive, setExtractArchive] = useState<string | null>(null);
  const [password, setPassword] = useState('');
  const [compressionLevel, setCompressionLevel] = useState(() => localStorage.getItem('compressionLevel') || 'normal');
  const [loading, setLoading] = useState(false);
  const [language, setLanguage] = useState<Language>(() => (localStorage.getItem('language') as Language) || 'en');
  const [theme, setTheme] = useState<Theme>(() => (localStorage.getItem('theme') as Theme) || 'system');
  const [progress, setProgress] = useState<ProgressPayload>({ current: 0, total: 0, message: '' });
  const [isDragging, setIsDragging] = useState(false);

  useEffect(() => {
    localStorage.setItem('compressionLevel', compressionLevel);
  }, [compressionLevel]);

  useEffect(() => {
    localStorage.setItem('language', language);
  }, [language]);

  useEffect(() => {
    localStorage.setItem('theme', theme);

    const root = window.document.documentElement;
    root.classList.remove('light', 'dark');

    if (theme === 'system') {
      const systemTheme = window.matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light';
      root.classList.add(systemTheme);

      const mediaQuery = window.matchMedia('(prefers-color-scheme: dark)');
      const handleChange = (e: MediaQueryListEvent) => {
        root.classList.remove('light', 'dark');
        root.classList.add(e.matches ? 'dark' : 'light');
      };

      mediaQuery.addEventListener('change', handleChange);
      return () => mediaQuery.removeEventListener('change', handleChange);
    } else {
      root.classList.add(theme);
    }
  }, [theme]);

  const t = translations[language];

  useEffect(() => {
    let unlisten = () => { };
    let cancelled = false;

    async function setupListeners() {
      const listeners = await Promise.all([
        listen<ProgressPayload>('progress', (event) => {
          setProgress(event.payload);
        }),
        listen('tauri://drag-enter', () => {
          setIsDragging(true);
        }),
        listen('tauri://drag-leave', () => {
          setIsDragging(false);
        }),
        listen('tauri://drag-drop', (event) => {
          setIsDragging(false);

          const payload = event.payload as DragDropPayload | string[];
          // Handle both possible payload structures (though usually it's { paths: [] } in v2)
          const droppedPaths = (payload as DragDropPayload).paths ? (payload as DragDropPayload).paths : (payload as string[]);

          if (droppedPaths && Array.isArray(droppedPaths) && droppedPaths.length > 0) {
            if (activeTab === 'extract' && droppedPaths.length === 1 && droppedPaths[0].endsWith('.iro')) {
              setExtractArchive(droppedPaths[0]);
            } else {
              if (activeTab !== 'archive') {
                setActiveTab('archive');
              }
              setFiles(prev => {
                // Filter out duplicates that are already in the list
                const newFiles = droppedPaths.filter(p => !prev.includes(p));
                return [...prev, ...newFiles];
              });
            }
          }
        })
      ]);

      if (cancelled) {
        listeners.forEach(fn => fn());
      } else {
        unlisten = () => listeners.forEach(fn => fn());
      }
    }

    setupListeners();

    return () => {
      cancelled = true;
      unlisten();
    };
  }, [activeTab]);

  // HTML5 Drag and Drop fallback (or visual feedback)
  const handleDragOver = (e: React.DragEvent) => {
    e.preventDefault();
  };

  const handleDrop = (e: React.DragEvent) => {
    e.preventDefault();
    // We rely on tauri://file-drop event for actual paths
  };

  const handleSelectFiles = async () => {
    try {
      const selected = await open({
        multiple: true,
        directory: false,
      });
      if (selected) {
        // selected can be string[] or null
        if (Array.isArray(selected)) {
          setFiles(prev => [...prev, ...selected]);
        } else if (typeof selected === 'string') {
          setFiles(prev => [...prev, selected]);
        }
      }
    } catch (err) {
      console.error(err);
    }
  };

  const handleSelectArchive = async () => {
    try {
      const selected = await open({
        multiple: false,
        directory: false,
        filters: [{
          name: 'Iro Archives',
          extensions: ['iro']
        }]
      });
      if (selected && typeof selected === 'string') {
        setExtractArchive(selected);
      }
    } catch (err) {
      console.error(err);
    }
  };

  const handleCreateArchive = async () => {
    if (files.length === 0) return;

    // Ask for save location
    const savePath = await save({
      filters: [{
        name: 'Iro Archive',
        extensions: ['iro']
      }],
      defaultPath: 'archive.iro'
    });

    if (!savePath) return;

    setLoading(true);
    setProgress({ current: 0, total: 0, message: '' });
    try {
      await invoke('compress', {
        files,
        password,
        level: compressionLevel,
        outputPath: savePath
      });
      setFiles([]);
      setPassword('');
      toast.success(t.archiveCreated);
    } catch (err) {
      console.error(err);
      toast.error(`${t.failedToCreate}: ${err}`);
    } finally {
      setLoading(false);
      setProgress({ current: 0, total: 0, message: '' });
    }
  };

  const handleExtract = async () => {
    if (!extractArchive) return;

    // Ask for extract location
    const extractDir = await open({
      directory: true,
      multiple: false,
      title: 'Select Extraction Directory'
    });

    if (!extractDir) return;

    setLoading(true);
    setProgress({ current: 0, total: 0, message: '' });
    try {
      await invoke('extract', {
        archivePath: extractArchive,
        password,
        outputDir: extractDir
      });
      setExtractArchive(null);
      setPassword('');
      toast.success(t.archiveExtracted);
    } catch (err) {
      console.error(err);
      toast.error(`${t.failedToExtract}: ${err}`);
    } finally {
      setLoading(false);
      setProgress({ current: 0, total: 0, message: '' });
    }
  };

  return (
    <div className="flex h-screen bg-background text-foreground font-sans overflow-hidden">
      <Toaster />
      {/* Sidebar */}
      <aside className="w-16 md:w-64 border-r border-border bg-muted/30 flex flex-col transition-all duration-300">
        <div className="p-4 md:p-6 flex items-center justify-center md:justify-start gap-2 border-b border-border/50">
          <div className="w-8 h-8 bg-primary rounded-lg flex items-center justify-center text-primary-foreground shrink-0">
            <Archive className="w-5 h-5" />
          </div>
          <span className="font-bold text-lg tracking-tight hidden md:block">{t.appTitle}</span>
        </div>

        <nav className="flex-1 p-2 md:p-4 space-y-2">
          <SidebarItem
            icon={<Archive size={20} />}
            label={t.archive}
            active={activeTab === 'archive'}
            onClick={() => setActiveTab('archive')}
          />
          <SidebarItem
            icon={<Download size={20} />}
            label={t.extract}
            active={activeTab === 'extract'}
            onClick={() => setActiveTab('extract')}
          />
          <SidebarItem
            icon={<Settings size={20} />}
            label={t.settings}
            active={activeTab === 'settings'}
            onClick={() => setActiveTab('settings')}
          />
        </nav>

        <div className="p-4 border-t border-border/50 text-xs text-muted-foreground text-center hidden md:block">
          v0.1.0
        </div>
      </aside>

      {/* Main Content */}
      <main className="flex-1 flex flex-col relative min-w-0 overflow-hidden">
        {isDragging && (
          <div className="absolute inset-0 z-50 bg-background/80 backdrop-blur-sm flex items-center justify-center border-2 border-primary border-dashed m-4 rounded-xl">
            <div className="text-center">
              <FolderOpen size={48} className="mx-auto mb-4 text-primary animate-bounce" />
              <h3 className="text-2xl font-bold text-primary">{t.dropFiles}</h3>
            </div>
          </div>
        )}
        {activeTab === 'archive' && (
          <div className="flex-1 flex flex-col p-4 md:p-8 overflow-y-auto">
            <header className="mb-6 md:mb-8">
              <h1 className="text-xl md:text-2xl font-bold mb-2">{t.createArchive}</h1>
              <p className="text-sm md:text-base text-muted-foreground">{t.createArchiveDesc}</p>
            </header>

            {loading && progress.total > 0 && (
              <div className="mb-6 p-4 border border-border rounded-xl bg-muted/20">
                <div className="flex justify-between text-sm mb-2">
                  <span>{progress.message || t.compressing}</span>
                  <span>{Math.round((progress.current / progress.total) * 100)}%</span>
                </div>
                <div className="h-2 bg-muted rounded-full overflow-hidden">
                  <div
                    className="h-full bg-primary transition-all duration-300 ease-out"
                    style={{ width: `${(progress.current / progress.total) * 100}%` }}
                  />
                </div>
              </div>
            )}

            {files.length === 0 ? (
              <div
                className="flex-1 border-2 border-dashed border-muted-foreground/25 rounded-xl flex flex-col items-center justify-center p-8 md:p-12 transition-colors hover:border-primary/50 hover:bg-muted/20 min-h-[200px]"
                onDrop={handleDrop}
                onDragOver={handleDragOver}
              >
                <div className="w-16 h-16 bg-muted rounded-full flex items-center justify-center mb-4 text-muted-foreground">
                  <FolderOpen size={32} />
                </div>
                <h3 className="text-lg font-medium mb-1">{t.dropFiles}</h3>
                <p className="text-sm text-muted-foreground mb-6">{t.orClick}</p>
                <button
                  onClick={handleSelectFiles}
                  className="px-4 py-2 bg-primary text-primary-foreground rounded-md hover:bg-primary/90 transition-colors font-medium text-sm"
                >
                  {t.selectFiles}
                </button>
              </div>
            ) : (
              <div className="flex-1 border border-border rounded-xl overflow-hidden flex flex-col min-h-[200px]">
                <div className="flex-1 overflow-auto p-4 space-y-2">
                  {files.map((file, i) => (
                    <div key={i} className="flex items-center gap-3 p-3 bg-muted/30 rounded-lg group">
                      <div className="w-8 h-8 bg-background rounded flex items-center justify-center text-muted-foreground">
                        <FileArchive size={16} />
                      </div>
                      <span className="text-sm truncate flex-1 font-medium">{file}</span>
                      <button
                        onClick={() => setFiles(files.filter((_, idx) => idx !== i))}
                        className="opacity-0 group-hover:opacity-100 p-2 text-muted-foreground hover:text-destructive transition-all"
                      >
                        <X size={16} />
                      </button>
                    </div>
                  ))}
                </div>
                <div className="p-4 border-t border-border bg-muted/10 flex justify-end gap-3">
                  <button
                    onClick={() => setFiles([])}
                    className="px-4 py-2 text-sm font-medium text-muted-foreground hover:text-foreground transition-colors"
                    disabled={loading}
                  >
                    {t.clear}
                  </button>
                  <button
                    onClick={handleCreateArchive}
                    disabled={loading}
                    className="px-4 py-2 bg-primary text-primary-foreground rounded-md hover:bg-primary/90 transition-colors font-medium text-sm shadow-sm flex items-center gap-2"
                  >
                    {loading && <Loader2 size={16} className="animate-spin" />}
                    {loading ? t.compressing : t.createArchive}
                  </button>
                </div>
              </div>
            )}

            <div className="mt-6 md:mt-8 grid grid-cols-1 md:grid-cols-2 gap-4 md:gap-6">
              <div className="space-y-2">
                <label className="text-sm font-medium">{t.passwordProtection}</label>
                <input
                  type="password"
                  placeholder={t.optionalPassword}
                  className="w-full px-3 py-2 rounded-md border border-input bg-background focus:outline-none focus:ring-2 focus:ring-ring"
                  value={password}
                  onChange={(e) => setPassword(e.target.value)}
                />
              </div>
              <div className="space-y-2">
                <label className="text-sm font-medium">{t.compressionLevel}</label>
                <select
                  className="w-full px-3 py-2 rounded-md border border-input bg-background focus:outline-none focus:ring-2 focus:ring-ring"
                  value={compressionLevel}
                  onChange={(e) => setCompressionLevel(e.target.value)}
                >
                  <option value="store">{t.store}</option>
                  <option value="fast">{t.fast}</option>
                  <option value="normal">{t.normal}</option>
                  <option value="best">{t.best}</option>
                </select>
              </div>
            </div>
          </div>
        )}

        {activeTab === 'extract' && (
          <div className="flex-1 flex flex-col p-4 md:p-8 overflow-y-auto">
            <header className="mb-6 md:mb-8">
              <h1 className="text-xl md:text-2xl font-bold mb-2">{t.extractArchive}</h1>
              <p className="text-sm md:text-base text-muted-foreground">{t.extractArchiveDesc}</p>
            </header>

            {loading && progress.total > 0 && (
              <div className="mb-6 p-4 border border-border rounded-xl bg-muted/20">
                <div className="flex justify-between text-sm mb-2">
                  <span>{progress.message || t.extracting}</span>
                  <span>{Math.round((progress.current / progress.total) * 100)}%</span>
                </div>
                <div className="h-2 bg-muted rounded-full overflow-hidden">
                  <div
                    className="h-full bg-primary transition-all duration-300 ease-out"
                    style={{ width: `${(progress.current / progress.total) * 100}%` }}
                  />
                </div>
              </div>
            )}

            <div className="flex-1 flex flex-col gap-6">
              <div className="p-6 border border-border rounded-xl bg-card">
                <label className="text-sm font-medium mb-2 block">{t.archiveFile}</label>
                <div className="flex gap-3">
                  <input
                    type="text"
                    readOnly
                    value={extractArchive || ''}
                    placeholder={t.noFileSelected}
                    className="flex-1 px-3 py-2 rounded-md border border-input bg-muted/50 text-sm"
                  />
                  <button
                    onClick={handleSelectArchive}
                    className="px-4 py-2 bg-secondary text-secondary-foreground rounded-md hover:bg-secondary/80 transition-colors font-medium text-sm"
                  >
                    {t.browse}
                  </button>
                </div>
              </div>

              <div className="p-6 border border-border rounded-xl bg-card flex-1 flex flex-col justify-center items-center text-center space-y-4">
                {extractArchive ? (
                  <>
                    <div className="w-16 h-16 bg-primary/10 rounded-full flex items-center justify-center text-primary">
                      <FileArchive size={32} />
                    </div>
                    <div>
                      <h3 className="text-lg font-medium">{t.readyToExtract}</h3>
                      <p className="text-sm text-muted-foreground mt-1 max-w-md truncate px-4">
                        {extractArchive}
                      </p>
                    </div>
                    <div className="w-full max-w-xs space-y-2">
                      <input
                        type="password"
                        placeholder={t.passwordIfEncrypted}
                        className="w-full px-3 py-2 rounded-md border border-input bg-background focus:outline-none focus:ring-2 focus:ring-ring text-center"
                        value={password}
                        onChange={(e) => setPassword(e.target.value)}
                        autoFocus
                      />
                      <button
                        onClick={handleExtract}
                        disabled={loading}
                        className="w-full px-8 py-3 bg-primary text-primary-foreground rounded-lg hover:bg-primary/90 transition-all font-medium shadow-lg hover:shadow-xl active:scale-95 flex items-center justify-center gap-2"
                      >
                        {loading && <Loader2 size={16} className="animate-spin" />}
                        {loading ? t.extracting : t.extractNow}
                      </button>
                    </div>
                  </>
                ) : (
                  <div className="text-muted-foreground">
                    <p>{t.selectArchiveToBegin}</p>
                  </div>
                )}
              </div>
            </div>
          </div>
        )}

        {activeTab === 'settings' && (
          <div className="flex-1 flex flex-col p-4 md:p-8 overflow-y-auto">
            <header className="mb-6 md:mb-8">
              <h1 className="text-xl md:text-2xl font-bold mb-2">{t.settings}</h1>
              <p className="text-sm md:text-base text-muted-foreground">{t.settings}</p>
            </header>

            <div className="space-y-4 md:space-y-6 max-w-2xl">
              <div className="p-4 md:p-6 border border-border rounded-xl bg-card space-y-4">
                <h3 className="font-medium text-lg">{t.general}</h3>

                <div className="flex items-center justify-between">
                  <div>
                    <div className="font-medium text-sm">{t.theme}</div>
                    <div className="text-xs text-muted-foreground">{t.selectTheme}</div>
                  </div>
                  <select
                    className="px-3 py-1.5 rounded-md border border-input bg-background text-sm"
                    value={theme}
                    onChange={(e) => setTheme(e.target.value as Theme)}
                  >
                    <option value="system">{t.system}</option>
                    <option value="light">{t.light}</option>
                    <option value="dark">{t.dark}</option>
                  </select>
                </div>

                <div className="flex items-center justify-between">
                  <div>
                    <div className="font-medium text-sm">{t.language}</div>
                    <div className="text-xs text-muted-foreground">{t.appLanguage}</div>
                  </div>
                  <select
                    className="px-3 py-1.5 rounded-md border border-input bg-background text-sm"
                    value={language}
                    onChange={(e) => setLanguage(e.target.value as Language)}
                  >
                    <option value="en">English</option>
                    <option value="zh">中文</option>
                  </select>
                </div>
              </div>

              <div className="p-4 md:p-6 border border-border rounded-xl bg-card space-y-4">
                <h3 className="font-medium text-lg">{t.compressionLevel}</h3>

                <div className="flex items-center justify-between">
                  <div>
                    <div className="font-medium text-sm">{t.defaultLevel}</div>
                    <div className="text-xs text-muted-foreground">{t.defaultLevelDesc}</div>
                  </div>
                  <select
                    className="px-3 py-1.5 rounded-md border border-input bg-background text-sm"
                    value={compressionLevel}
                    onChange={(e) => setCompressionLevel(e.target.value)}
                  >
                    <option value="normal">{t.normal}</option>
                    <option value="fast">{t.fast}</option>
                    <option value="best">{t.best}</option>
                    <option value="store">{t.store}</option>
                  </select>
                </div>
              </div>
            </div>
          </div>
        )}
      </main>
    </div>
  );
}

interface SidebarItemProps {
  icon: ReactNode;
  label: string;
  active: boolean;
  onClick: () => void;
}

function SidebarItem({ icon, label, active, onClick }: SidebarItemProps) {
  return (
    <button
      onClick={onClick}
      className={cn(
        "w-full flex items-center justify-center md:justify-start gap-3 px-3 py-2 rounded-md text-sm font-medium transition-colors",
        active
          ? "bg-primary/10 text-primary"
          : "text-muted-foreground hover:bg-muted hover:text-foreground"
      )}
      title={label}
    >
      {icon}
      <span className="hidden md:inline">{label}</span>
    </button>
  );
}

export default App;
