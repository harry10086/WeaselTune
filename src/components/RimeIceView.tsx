import React, { useState, useEffect, useMemo } from 'react';
import { CandidateSortingCard } from './CandidateSortingCard';
import { SchemaListCard } from './SchemaListCard';
import { CustomLuaCard } from './CustomLuaCard';
import { ShiEmojiCard } from './ShiEmojiCard';
import { FuzzyPinyinConfig, RimeIceToggles, DictFileInfo, CustomDictItem, CustomLuaScriptItem, ShiEmojiConfig, SchemaItem, SchemeFeatureItem, SchemaDictMountsInfo, GrammarModelItem } from '../types';
import {
  Smile,
  Sparkles,
  BookMarked,
  Database,
  BookOpen,
  FolderOpen,
  ExternalLink,
  FileText,
  Languages,
  Type,
  Quote,
  Copy,
  Check,
  Compass,
  Download,
  Plus,
  Trash2,
  ShieldCheck,
  X,
  Cpu,
} from 'lucide-react';
import { invoke } from '@tauri-apps/api/core';

interface SchemaStateConfig {
  schema_id: string;
  fuzzy_pinyin: FuzzyPinyinConfig;
  toggles: RimeIceToggles;
}

interface RimeIceViewProps {
  mode?: 'full' | 'schema_dicts' | 'switches';
  fuzzy: FuzzyPinyinConfig;
  toggles: RimeIceToggles;
  dictFiles?: DictFileInfo[];
  customDicts?: CustomDictItem[];
  customLuaScripts?: CustomLuaScriptItem[];
  shiEmoji?: ShiEmojiConfig;
  shiEmojiInstalled?: boolean;
  switcherHotkeys?: string[];
  schemas?: SchemaItem[];
  userDir?: string;
  availableGrammarModels?: GrammarModelItem[];
  onFuzzyChange: (fuzzy: FuzzyPinyinConfig) => void;
  onTogglesChange: (toggles: RimeIceToggles) => void;
  onCustomDictsChange?: (customDicts: CustomDictItem[]) => void;
  onCustomLuaScriptsChange?: (scripts: CustomLuaScriptItem[]) => void;
  onShiEmojiChange?: (next: ShiEmojiConfig) => void;
  onSchemasChange?: (schemas: SchemaItem[]) => void;
  onNavigateToStore?: () => void;
  onRefresh?: () => Promise<void>;
}

export const RimeIceView: React.FC<RimeIceViewProps> = ({
  mode = 'full',
  fuzzy,
  toggles,
  dictFiles,
  customDicts = [],
  customLuaScripts = [],
  shiEmoji,
  shiEmojiInstalled = false,
  switcherHotkeys,
  schemas = [],
  userDir,
  availableGrammarModels = [],
  onFuzzyChange,
  onTogglesChange,
  onCustomDictsChange,
  onCustomLuaScriptsChange,
  onShiEmojiChange,
  onSchemasChange,
  onNavigateToStore,
  onRefresh,
}) => {
  const showSchemaDicts = mode === 'full' || mode === 'schema_dicts';
  const showSwitches = mode === 'full' || mode === 'switches';

  // 过滤内部反查专用组件（如 radical_pinyin 部件拆字、wanxiang_reverse 反查辅码）
  const validSchemas = useMemo(() => {
    return schemas.filter((s) => s.id !== 'radical_pinyin' && s.id !== 'wanxiang_reverse');
  }, [schemas]);

  // 识别当前已启用的主力方案
  const activePrimarySchemaId = useMemo(() => {
    const firstEnabled = validSchemas.find((s) => s.enabled);
    return firstEnabled ? firstEnabled.id : (validSchemas[0]?.id || 'rime_ice');
  }, [validSchemas]);

  // 手册专区当前浏览的方案（独立状态，仅用于手册指令与特性展示，绝不影响下方词库与开关设置）
  const [manualSchemaId, setManualSchemaId] = useState<string>(() => activePrimarySchemaId);

  // 词库与特性配置关联的方案（默认绑定当前主力方案，并可由用户在词库区独立切换）
  const [selectedSchemaId, setSelectedSchemaId] = useState<string>(() => activePrimarySchemaId);

  useEffect(() => {
    setSelectedSchemaId(activePrimarySchemaId);
    setManualSchemaId(activePrimarySchemaId);
  }, [activePrimarySchemaId]);

  const isIceDoublePinyin = [
    'double_pinyin',
    'double_pinyin_flypy',
    'double_pinyin_mspy',
    'double_pinyin_sogou',
    'double_pinyin_abc',
    'double_pinyin_jiajia',
    'double_pinyin_ziguang',
  ].includes(selectedSchemaId);
  const isIce = selectedSchemaId === 'rime_ice' || isIceDoublePinyin;
  const isFrost = selectedSchemaId.includes('frost');
  const isMint = selectedSchemaId.includes('mint');
  const isWanxiang = selectedSchemaId.includes('wanxiang');
  const isNonFullPinyin =
    isIceDoublePinyin ||
    selectedSchemaId.includes('double_pinyin') ||
    selectedSchemaId.includes('flypy') ||
    selectedSchemaId.includes('mspy') ||
    selectedSchemaId.includes('sogou') ||
    selectedSchemaId.includes('ziguang') ||
    selectedSchemaId.includes('jiajia') ||
    selectedSchemaId.includes('t9') ||
    selectedSchemaId.includes('wubi') ||
    selectedSchemaId.includes('moqi') ||
    selectedSchemaId.includes('stroke') ||
    selectedSchemaId.includes('cangjie') ||
    selectedSchemaId.includes('bopomofo');
  const [features, setFeatures] = useState<SchemeFeatureItem[]>([]);
  const [featuresLoading, setFeaturesLoading] = useState<boolean>(false);
  const [mountsInfo, setMountsInfo] = useState<SchemaDictMountsInfo | null>(null);
  const [mountsLoading, setMountsLoading] = useState<boolean>(false);
  const [categoryFilter, setCategoryFilter] = useState<string>('all');
  const [copiedTrigger, setCopiedTrigger] = useState<string | null>(null);
  const [hoveredFeatureIdx, setHoveredFeatureIdx] = useState<number | null>(null);
  const [tooltipPos, setTooltipPos] = useState<{ openDown: boolean; alignRight: boolean }>({ openDown: false, alignRight: false });

  const getRecommendedGrammarLens = (modelName: string, targetIsWanxiang: boolean) => {
    const isWxModel = (modelName || '').toLowerCase().includes('wanxiang');
    if (isWxModel) {
      return { max: 6, min: targetIsWanxiang ? 2 : 3 };
    }
    return { max: 5, min: 2 };
  };

  const [importing, setImporting] = useState(false);
  const [newDictModalOpen, setNewDictModalOpen] = useState(false);
  const [newDictName, setNewDictName] = useState('');
  const [creating, setCreating] = useState(false);
  const [actionNotice, setActionNotice] = useState<string | null>(null);

  const showNotice = (msg: string) => {
    setActionNotice(msg);
    setTimeout(() => setActionNotice(null), 4000);
  };

  const handleImportCustomDict = async () => {
    if (!userDir) return;
    setImporting(true);
    try {
      const imported = await invoke<CustomDictItem | null>('import_custom_dict', { userDir });
      if (imported) {
        showNotice(`已成功导入词库: ${imported.file_name}，已自动开启挂载！记得点击右上角“保存补丁”生效。`);
        if (onCustomDictsChange) {
          const current = [...customDicts];
          const idx = current.findIndex((d) => d.file_name === imported.file_name);
          if (idx >= 0) {
            current[idx] = imported;
          } else {
            current.push(imported);
          }
          onCustomDictsChange(current);
        }
        if (onRefresh) await onRefresh();
      }
    } catch (err: any) {
      showNotice(`导入词库失败: ${err?.toString() || err}`);
    } finally {
      setImporting(false);
    }
  };

  const handleCreateEmptyDict = async () => {
    if (!userDir || !newDictName.trim()) return;
    setCreating(true);
    try {
      const created = await invoke<CustomDictItem>('create_empty_custom_dict', {
        userDir,
        name: newDictName.trim(),
      });
      showNotice(`已成功新建词库: ${created.file_name}，正在调出编辑器...`);
      setNewDictModalOpen(false);
      setNewDictName('');
      if (onCustomDictsChange) {
        const current = [...customDicts];
        current.push(created);
        onCustomDictsChange(current);
      }
      if (onRefresh) await onRefresh();
      try {
        await invoke('open_file_in_editor', { path: created.full_path });
      } catch (_) {}
    } catch (err: any) {
      showNotice(`新建词库失败: ${err?.toString() || err}`);
    } finally {
      setCreating(false);
    }
  };

  const handleToggleCustomDict = (name: string, enabled: boolean) => {
    if (!onCustomDictsChange) return;
    const updated = customDicts.map((d) => (d.name === name ? { ...d, enabled } : d));
    onCustomDictsChange(updated);
  };

  const handleDeleteCustomDict = async (fileName: string) => {
    if (!userDir) return;
    if (!window.confirm(`确定要彻底删除外挂词库文件 “${fileName}” 吗？此操作无法撤销。`)) return;
    try {
      await invoke('delete_custom_dict', { userDir, fileName });
      showNotice(`已删除词库: ${fileName}`);
      if (onCustomDictsChange) {
        onCustomDictsChange(customDicts.filter((d) => d.file_name !== fileName));
      }
      if (onRefresh) await onRefresh();
    } catch (err: any) {
      showNotice(`删除词库失败: ${err?.toString() || err}`);
    }
  };

  // 1. 手册特性加载：仅当 manualSchemaId 或 userDir 变化时拉取，绝不影响词库挂载与开关
  useEffect(() => {
    if (!userDir || !showSchemaDicts) return;
    setFeaturesLoading(true);
    invoke<SchemeFeatureItem[]>('get_schema_features', {
      userDir,
      schemaId: manualSchemaId,
    })
      .then((res) => setFeatures(res))
      .catch((err) => console.error('Failed to get schema features:', err))
      .finally(() => setFeaturesLoading(false));
  }, [userDir, manualSchemaId, showSchemaDicts]);

  // 2. 词库挂载与特性配置：按 selectedSchemaId（绑定当前主力方案）拉取
  useEffect(() => {
    if (!userDir) return;
    if (showSchemaDicts) {
      setMountsLoading(true);
      invoke<SchemaDictMountsInfo>('get_schema_dict_mounts', {
        userDir,
        schemaId: selectedSchemaId,
      })
        .then((res) => setMountsInfo(res))
        .catch((err) => console.error('Failed to get schema dict mounts:', err))
        .finally(() => setMountsLoading(false));
    }

    // 按方案动态拉取该方案专属的模糊音与特性开关状态
    invoke<SchemaStateConfig>('get_schema_state_config', {
      userDir,
      schemaId: selectedSchemaId,
    })
      .then((res) => {
        if (res) {
          onFuzzyChange(res.fuzzy_pinyin);
          onTogglesChange(res.toggles);
        }
      })
      .catch((err) => console.error('Failed to get schema state config:', err));
  }, [userDir, selectedSchemaId, showSchemaDicts]);

  const handleCopy = (text: string) => {
    navigator.clipboard.writeText(text);
    setCopiedTrigger(text);
    setTimeout(() => setCopiedTrigger(null), 1800);
  };

  const handleToggleMountTable = async (tableName: string, enabled: boolean) => {
    if (!userDir) return;
    // 乐观更新挂载列表状态
    if (mountsInfo) {
      setMountsInfo({
        ...mountsInfo,
        mounted_tables: mountsInfo.mounted_tables.map((t) =>
          t.name === tableName ? { ...t, enabled } : t
        ),
      });
    }

    // 若当前为雾凇拼音或雾凇双拼，联动更新对应 toggles 状态
    if (isIce) {
      if (tableName.includes('41448')) {
        updateToggles({ dict_large_char: enabled });
      } else if (tableName.includes('tencent')) {
        updateToggles({ dict_tencent: enabled });
      } else if (tableName.endsWith('ext')) {
        updateToggles({ dict_ext: enabled });
      } else if (tableName.endsWith('others')) {
        updateToggles({ dict_others: enabled });
      }
    }

    try {
      const updated = await invoke<SchemaDictMountsInfo>('toggle_dict_mount_table', {
        userDir,
        schemaId: selectedSchemaId,
        tableName,
        enabled,
      });
      setMountsInfo(updated);
      showNotice(`${enabled ? '已开启挂载' : '已停用挂载'}: ${tableName}`);
      if (onRefresh) {
        await onRefresh();
      }
    } catch (err: any) {
      showNotice(`切换挂载状态失败: ${err?.toString() || err}`);
      invoke<SchemaDictMountsInfo>('get_schema_dict_mounts', {
        userDir,
        schemaId: selectedSchemaId,
      })
        .then((res) => setMountsInfo(res))
        .catch(() => {});
    }
  };

  const updateFuzzy = (partial: Partial<FuzzyPinyinConfig>) => {
    onFuzzyChange({ ...fuzzy, ...partial });
  };

  const updateToggles = (partial: Partial<RimeIceToggles>) => {
    let next = { ...toggles, ...partial };
    // 互斥处理：雾凇/白霜的候选词拼音提示 (spelling_hints) 与中译英释义共用中文候选注释槽位；
    // 万象拼音中 tone_hint 显示在中文候选旁、english_chinese 显示在英文候选旁，二者互不冲突，无需互斥。
    if (!isWanxiang) {
      if (partial.spelling_hints === true) {
        next.dict_comment_chinese_to_english = false;
        next.dict_comment_chinese_to_japanese = false;
        next.dict_comment_english_to_chinese = false;
        next.chinese_english = false;
        showNotice('已开启候选词旁拼音标注（已自动互斥关闭词典释义）');
      } else if (
        partial.dict_comment_chinese_to_english === true ||
        partial.dict_comment_chinese_to_japanese === true ||
        partial.dict_comment_english_to_chinese === true ||
        partial.chinese_english === true
      ) {
        const notices: string[] = [];
        if (next.spelling_hints) {
          next.spelling_hints = false;
          notices.push('已自动互斥关闭候选词旁拼音标注');
        }
        if (partial.dict_comment_chinese_to_english === true && toggles.dict_comment_chinese_to_japanese) {
          next.dict_comment_chinese_to_japanese = false;
          notices.push('已自动互斥关闭中译日');
        } else if (partial.dict_comment_chinese_to_japanese === true && toggles.dict_comment_chinese_to_english) {
          next.dict_comment_chinese_to_english = false;
          notices.push('已自动互斥关闭中译英');
        }
        if (notices.length > 0) {
          showNotice(`已开启词典释义（${notices.join('，')}）`);
        }
      }
    }
    onTogglesChange(next);
  };

  const filteredFeatures = categoryFilter === 'all'
    ? features
    : features.filter((f) => f.category === categoryFilter);

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: '22px' }}>
      {showSchemaDicts && (
        <>
          {/* 方案特色智能功能与快捷指令手册专区 */}
      <div className="glass-panel" style={{ padding: '24px', borderRadius: '16px' }}>
        <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', marginBottom: '8px' }}>
          <div style={{ display: 'flex', alignItems: 'center', gap: '10px' }}>
            <Compass size={22} color="#38bdf8" />
            <span style={{ fontSize: '17px', fontWeight: 700, color: 'var(--text-main)' }}>
              方案特色智能功能与快捷指令手册
            </span>
          </div>

          {/* 方案切换选择 (仅展示当前已启用的主力方案，未启用的放入下拉选择) */}
          {validSchemas.length > 0 && (
            <div style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
              <div style={{ display: 'flex', gap: '4px', flexWrap: 'wrap' }}>
                {(validSchemas.filter((s) => s.enabled).length > 0 ? validSchemas.filter((s) => s.enabled) : validSchemas.slice(0, 3)).map((s) => {
                  const isCur = s.id === manualSchemaId;
                  return (
                    <button
                      key={s.id}
                      type="button"
                      onClick={() => setManualSchemaId(s.id)}
                      style={{
                        padding: '4px 11px',
                        borderRadius: '6px',
                        fontSize: '12px',
                        fontWeight: isCur ? 700 : 500,
                        backgroundColor: isCur ? 'rgba(56, 189, 248, 0.2)' : 'var(--bg-tertiary)',
                        color: isCur ? 'var(--accent)' : 'var(--text-muted)',
                        border: isCur ? '1px solid var(--accent)' : '1px solid var(--border)',
                        cursor: 'pointer',
                        transition: 'all 0.15s ease',
                      }}
                    >
                      {s.name}
                    </button>
                  );
                })}
              </div>

              {validSchemas.filter((s) => !s.enabled).length > 0 && (
                <select
                  value={validSchemas.filter((s) => s.enabled).some((s) => s.id === manualSchemaId) ? '' : manualSchemaId}
                  onChange={(e) => {
                    if (e.target.value) setManualSchemaId(e.target.value);
                  }}
                  style={{
                    padding: '4px 10px',
                    borderRadius: '6px',
                    fontSize: '12px',
                    backgroundColor: 'var(--bg-tertiary)',
                    color: !validSchemas.filter((s) => s.enabled).some((s) => s.id === manualSchemaId) ? '#38bdf8' : 'var(--text-dim)',
                    border: !validSchemas.filter((s) => s.enabled).some((s) => s.id === manualSchemaId) ? '1px solid #38bdf8' : '1px solid var(--border)',
                    cursor: 'pointer',
                    outline: 'none',
                  }}
                  title="查看未启用的其他方案特色手册"
                >
                  <option value="" disabled>查看其他未启用方案...</option>
                  {validSchemas.filter((s) => !s.enabled).map((s) => (
                    <option key={s.id} value={s.id}>{s.name} (未启用)</option>
                  ))}
                </select>
              )}
            </div>
          )}
        </div>

        <p style={{ fontSize: '13px', color: 'var(--text-muted)', marginBottom: '16px' }}>
          根据您选择的输入方案（如雾凇拼音、白霜拼音、薄荷输入法、万象输入法等），自动智能解析其内置的引导前缀、部件拆字反查、农历历法、金额转换及快捷指令，即学即用。
        </p>

        {/* 分类过滤标签 */}
        <div style={{ display: 'flex', gap: '6px', marginBottom: '16px', flexWrap: 'wrap' }}>
          {[
            { id: 'all', label: '全部指令' },
            { id: 'symbols', label: '🎯 符号与表情' },
            { id: 'lookup', label: '🔍 拆字与笔画' },
            { id: 'date_time', label: '📅 日期与农历' },
            { id: 'tools', label: '💰 大写与计算器' },
            { id: 'markdown', label: '📝 Markdown 语法' },
            { id: 'assist', label: '💡 智能纠错' },
          ].map((cat) => (
            <button
              key={cat.id}
              type="button"
              onClick={() => setCategoryFilter(cat.id)}
              style={{
                fontSize: '12px',
                padding: '4px 12px',
                borderRadius: '6px',
                fontWeight: categoryFilter === cat.id ? 700 : 500,
                backgroundColor: categoryFilter === cat.id ? 'var(--bg-elevated)' : 'transparent',
                color: categoryFilter === cat.id ? '#38bdf8' : '#94a3b8',
                border: categoryFilter === cat.id ? '1px solid #38bdf8' : '1px solid transparent',
                cursor: 'pointer',
              }}
            >
              {cat.label}
            </button>
          ))}
        </div>

        {/* 特性卡片展示网格 */}
        {featuresLoading ? (
          <div style={{ padding: '20px', textAlign: 'center', color: '#94a3b8', fontSize: '13px' }}>
            正在动态解析方案配置特性...
          </div>
        ) : (
          <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fill, minmax(230px, 1fr))', gap: '10px' }}>
            {filteredFeatures.map((item, idx) => (
              <div
                key={idx}
                onMouseEnter={(e) => {
                  const rect = e.currentTarget.getBoundingClientRect();
                  const openDown = rect.top < 240;
                  const alignRight = window.innerWidth - rect.left < 360;
                  setTooltipPos({ openDown, alignRight });
                  setHoveredFeatureIdx(idx);
                }}
                onMouseLeave={() => setHoveredFeatureIdx(null)}
                style={{
                  position: 'relative',
                  padding: '10px 12px',
                  borderRadius: '10px',
                  backgroundColor: 'var(--bg-tertiary)',
                  border: hoveredFeatureIdx === idx ? '1px solid rgba(56, 189, 248, 0.5)' : '1px solid var(--border)',
                  display: 'flex',
                  flexDirection: 'column',
                  gap: '5px',
                  transition: 'border-color 0.15s ease',
                  cursor: 'help',
                }}
              >
                <div style={{ display: 'flex', alignItems: 'flex-start', justifyContent: 'space-between', gap: '6px' }}>
                  <div style={{ display: 'flex', alignItems: 'center', flexWrap: 'wrap', gap: '5px 6px', minWidth: 0, flex: 1 }}>
                    <span
                      className="mono"
                      style={{
                        padding: '1px 6px',
                        borderRadius: '4px',
                        backgroundColor: 'rgba(56, 189, 248, 0.15)',
                        color: 'var(--accent)',
                        fontWeight: 700,
                        fontSize: '11.5px',
                        border: '1px solid rgba(56, 189, 248, 0.3)',
                        maxWidth: '100%',
                        whiteSpace: 'normal',
                        overflowWrap: 'anywhere',
                        lineHeight: 1.35,
                      }}
                    >
                      {item.trigger}
                    </span>
                    <span
                      style={{
                        fontSize: '13px',
                        fontWeight: 700,
                        color: 'var(--text-main)',
                        overflow: 'hidden',
                        textOverflow: 'ellipsis',
                        whiteSpace: 'nowrap',
                        minWidth: 0,
                        flex: '1 1 120px',
                      }}
                    >
                      {item.name}
                    </span>
                  </div>
                  <button
                    type="button"
                    onClick={(e) => {
                      e.stopPropagation();
                      handleCopy(item.example);
                    }}
                    style={{
                      display: 'inline-flex',
                      alignItems: 'center',
                      background: 'none',
                      border: 'none',
                      color: copiedTrigger === item.example ? '#34d399' : '#38bdf8',
                      cursor: 'pointer',
                      padding: '2px',
                      flexShrink: 0,
                    }}
                    title="复制示例"
                  >
                    {copiedTrigger === item.example ? <Check size={12} /> : <Copy size={12} />}
                  </button>
                </div>

                {/* 紧凑单行简介，鼠标悬停立即弹出全部内容 */}
                <div
                  style={{
                    fontSize: '11.5px',
                    color: 'var(--text-muted)',
                    lineHeight: '1.4',
                    overflow: 'hidden',
                    textOverflow: 'ellipsis',
                    whiteSpace: 'nowrap',
                  }}
                >
                  {item.description}
                </div>

                {hoveredFeatureIdx === idx && (
                  <div
                    style={{
                      position: 'absolute',
                      ...(tooltipPos.alignRight ? { right: '0' } : { left: '0' }),
                      ...(tooltipPos.openDown
                        ? { top: 'calc(100% + 8px)' }
                        : { bottom: 'calc(100% + 8px)' }),
                      minWidth: '260px',
                      maxWidth: '340px',
                      zIndex: 60,
                      padding: '12px 14px',
                      borderRadius: '10px',
                      backgroundColor: 'var(--bg-secondary)',
                      border: '1px solid var(--border-accent)',
                      boxShadow: '0 10px 28px rgba(0, 0, 0, 0.42)',
                      pointerEvents: 'none',
                      display: 'flex',
                      flexDirection: 'column',
                      gap: '6px',
                    }}
                  >
                    <div style={{ display: 'flex', alignItems: 'center', gap: '6px', fontSize: '12px', fontWeight: 700, color: 'var(--accent)' }}>
                      <span className="mono">{item.trigger}</span>
                      <span style={{ color: 'var(--text-main)' }}>{item.name}</span>
                    </div>
                    <div style={{ fontSize: '12px', color: 'var(--text-main)', lineHeight: 1.6, whiteSpace: 'pre-wrap' }}>
                      {item.description}
                    </div>
                    {item.example && (
                      <div style={{ fontSize: '11px', color: 'var(--text-muted)', lineHeight: 1.5, borderTop: '1px solid var(--border)', paddingTop: '6px', wordBreak: 'break-word' }}>
                        示例：{item.example}
                      </div>
                    )}
                  </div>
                )}
              </div>
            ))}
          </div>
        )}
      </div>

      {/* 输入方案选单与优先级（紧跟特色功能介绍之后，先看介绍再选方案进行设置） */}
      {onSchemasChange && (
        <SchemaListCard
          schemas={schemas}
          onSchemasChange={onSchemasChange}
          onSelectDefault={(newDefaultId) => {
            setSelectedSchemaId(newDefaultId);
            setManualSchemaId(newDefaultId);
          }}
        />
      )}

      {/* 词库与字表定制专区 (按方案动态智能解析真实主词库) */}
      <div className="glass-panel" style={{ padding: '24px', borderRadius: '16px' }}>
        <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', marginBottom: '8px', flexWrap: 'wrap', gap: '10px' }}>
          <div style={{ display: 'flex', alignItems: 'center', gap: '10px', fontSize: '17px', fontWeight: 700, color: 'var(--text-main)' }}>
            <Database size={20} color="#34d399" />
            <span>扩展词库与字表挂载清单</span>
            {mountsInfo && (
              <span
                style={{
                  fontSize: '11px',
                  fontWeight: 700,
                  padding: '2px 8px',
                  borderRadius: '6px',
                  backgroundColor: 'rgba(52, 211, 153, 0.15)',
                  color: '#34d399',
                  border: '1px solid rgba(52, 211, 153, 0.3)',
                }}
              >
                {mountsInfo.schema_name} 主词库
              </span>
            )}
          </div>

          <div style={{ display: 'flex', alignItems: 'center', gap: '10px', flexWrap: 'wrap' }}>
            {validSchemas.length > 1 && (
              <div style={{ display: 'flex', alignItems: 'center', gap: '6px' }}>
                <span style={{ fontSize: '12px', color: 'var(--text-dim)' }}>词库所属方案:</span>
                <select
                  value={selectedSchemaId}
                  onChange={(e) => setSelectedSchemaId(e.target.value)}
                  style={{
                    padding: '4px 8px',
                    borderRadius: '6px',
                    fontSize: '12px',
                    backgroundColor: 'var(--bg-tertiary)',
                    color: 'var(--text-main)',
                    border: '1px solid var(--border)',
                    outline: 'none',
                    cursor: 'pointer',
                  }}
                  title="切换查看或定制对应方案的专属扩展词典挂载清单"
                >
                  {validSchemas.map((s) => (
                    <option key={s.id} value={s.id}>
                      {s.name} {s.id === activePrimarySchemaId ? '(当前主力方案)' : s.enabled ? '(已启用)' : ''}
                    </option>
                  ))}
                </select>
              </div>
            )}

            {mountsInfo && mountsInfo.primary_dict_path && (
              <div style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
                <span className="mono" style={{ fontSize: '12px', color: 'var(--text-dim)' }}>
                  入口: {mountsInfo.primary_dict_file}
                </span>
                <button
                  type="button"
                  onClick={() => invoke('open_file_in_editor', { path: mountsInfo.primary_dict_path })}
                  title="在编辑器中直接查看或修改此方案主词库入口文件"
                  style={{
                    display: 'flex',
                    alignItems: 'center',
                    gap: '4px',
                    padding: '4px 10px',
                    borderRadius: '6px',
                    backgroundColor: 'var(--bg-tertiary)',
                    border: '1px solid var(--border)',
                    color: 'var(--accent)',
                    fontSize: '11px',
                    fontWeight: 600,
                    cursor: 'pointer',
                  }}
                >
                  <ExternalLink size={12} /> 打开主词库入口
                </button>
              </div>
            )}
          </div>
        </div>

        <p style={{ fontSize: '13px', color: 'var(--text-muted)', marginBottom: '18px' }}>
          {mountsInfo ? (
            <>
              当前展示方案【<strong style={{ color: 'var(--text-main)' }}>{mountsInfo.schema_name}</strong>】真实引用的词典挂载清单（共 {mountsInfo.mounted_tables.length} 个词典）。
              不同输入方案（薄荷、万象、白霜、雾凇等）拥有各自独立的主词典结构，已全面实现动态精准识别与按需挂载开关。
            </>
          ) : (
            '动态解析当前方案主词典中实际挂载的字表与词典清单，兼顾词汇丰富度与小狼毫部署速度。'
          )}
        </p>

        {/* 动态挂载卡片网格 */}
        {mountsLoading ? (
          <div style={{ padding: '24px', textAlign: 'center', color: 'var(--text-dim)', fontSize: '13px' }}>
            正在动态解析该方案的主词库入口与挂载清单...
          </div>
        ) : mountsInfo && mountsInfo.mounted_tables.length > 0 ? (
          <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(300px, 1fr))', gap: '12px', marginBottom: isIce ? '20px' : '0' }}>
            {mountsInfo.mounted_tables.map((table) => (
              <div
                key={table.name}
                style={{
                  display: 'flex',
                  alignItems: 'center',
                  justifyContent: 'space-between',
                  padding: '12px 14px',
                  borderRadius: '10px',
                  backgroundColor: 'var(--bg-tertiary)',
                  border: table.enabled ? '1px solid var(--border)' : '1px dashed var(--border-light)',
                  opacity: table.enabled ? 1 : 0.65,
                  gap: '12px',
                }}
              >
                <div style={{ minWidth: 0, flex: 1 }}>
                  <div style={{ display: 'flex', alignItems: 'center', gap: '6px', marginBottom: '3px', flexWrap: 'wrap' }}>
                    <span className="mono" style={{ fontSize: '13px', fontWeight: 700, color: 'var(--text-main)' }}>
                      {table.name}
                    </span>
                    <span
                      style={{
                        fontSize: '10px',
                        padding: '1px 5px',
                        borderRadius: '4px',
                        fontWeight: 700,
                        backgroundColor: table.enabled ? 'rgba(52, 211, 153, 0.15)' : 'rgba(148, 163, 184, 0.15)',
                        color: table.enabled ? '#34d399' : 'var(--text-dim)',
                      }}
                    >
                      {table.enabled ? '已挂载' : '注释未启用'}
                    </span>
                    {table.exists ? (
                      <span className="mono" style={{ fontSize: '10px', color: 'var(--text-dim)' }}>
                        {table.size_kb} KB
                      </span>
                    ) : (
                      <span style={{ fontSize: '10px', color: '#f59e0b', fontWeight: 600 }}>
                        (外部依赖)
                      </span>
                    )}
                  </div>
                  <div style={{ fontSize: '12px', color: 'var(--text-dim)', lineHeight: 1.4 }}>
                    {table.description}
                  </div>
                </div>

                <div style={{ flexShrink: 0, display: 'flex', alignItems: 'center', gap: '8px' }}>
                  <button
                    type="button"
                    onClick={() => {
                      if (userDir) {
                        const full = `${userDir}/${table.relative_path}`;
                        invoke('open_file_in_editor', { path: full }).catch(() => {
                          showNotice(`未找到物理文件: ${table.relative_path}`);
                        });
                      }
                    }}
                    title="在系统编辑器中打开此分词典"
                    style={{
                      padding: '4px 8px',
                      borderRadius: '6px',
                      fontSize: '11px',
                      backgroundColor: 'var(--bg-primary)',
                      border: '1px solid var(--border)',
                      color: 'var(--text-muted)',
                      cursor: 'pointer',
                    }}
                  >
                    查看
                  </button>

                  <label className="toggle-switch" title={table.enabled ? '点击停用挂载' : '点击启用挂载'}>
                    <input
                      type="checkbox"
                      checked={table.enabled}
                      onChange={(e) => handleToggleMountTable(table.name, e.target.checked)}
                    />
                    <span className="slider"></span>
                  </label>
                </div>
              </div>
            ))}
          </div>
        ) : (
          <div style={{ padding: '20px', textAlign: 'center', color: 'var(--text-dim)', fontSize: '13px' }}>
            未在此方案中解析到独立的 import_tables 挂载清单，方案可能使用单体词典或内置词表。
          </div>
        )}



        {/* 用户外挂扩展词库无损挂载专区 */}
        <div style={{ marginTop: '24px', paddingTop: '20px', borderTop: '1px solid var(--border)' }}>
          <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', marginBottom: '12px', flexWrap: 'wrap', gap: '10px' }}>
            <div style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
              <ShieldCheck size={18} color="#34d399" />
              <span style={{ fontSize: '15px', fontWeight: 700, color: 'var(--text-main)' }}>
                用户自定义外挂词库清单 (无损外挂 · 永不冲突)
              </span>
              <span
                style={{
                  fontSize: '11px',
                  padding: '2px 8px',
                  borderRadius: '12px',
                  backgroundColor: 'rgba(52, 211, 153, 0.15)',
                  color: '#34d399',
                  fontWeight: 600,
                }}
              >
                已挂载 {(customDicts || []).filter((d) => d.enabled).length} / {(customDicts || []).length} 个
              </span>
            </div>

            <div style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
              <button
                type="button"
                onClick={handleImportCustomDict}
                disabled={importing}
                style={{
                  display: 'flex',
                  alignItems: 'center',
                  gap: '6px',
                  padding: '6px 12px',
                  borderRadius: '7px',
                  backgroundColor: 'var(--bg-tertiary)',
                  border: '1px solid var(--border)',
                  color: '#38bdf8',
                  fontSize: '12px',
                  fontWeight: 600,
                  cursor: importing ? 'not-allowed' : 'pointer',
                }}
              >
                <Download size={13} /> {importing ? '正在选择...' : '导入新词库'}
              </button>

              <button
                type="button"
                onClick={() => setNewDictModalOpen(true)}
                style={{
                  display: 'flex',
                  alignItems: 'center',
                  gap: '6px',
                  padding: '6px 12px',
                  borderRadius: '7px',
                  backgroundColor: 'rgba(56, 189, 248, 0.15)',
                  border: '1px solid rgba(56, 189, 248, 0.3)',
                  color: '#38bdf8',
                  fontSize: '12px',
                  fontWeight: 600,
                  cursor: 'pointer',
                }}
              >
                <Plus size={13} /> 新建词库文件
              </button>
            </div>
          </div>

          <div
            style={{
              padding: '12px 14px',
              borderRadius: '8px',
              backgroundColor: 'rgba(56, 189, 248, 0.08)',
              border: '1px solid rgba(56, 189, 248, 0.2)',
              fontSize: '12px',
              color: 'var(--text-muted)',
              marginBottom: '16px',
              lineHeight: 1.6,
            }}
          >
            💡 <strong style={{ color: 'var(--text-main)' }}>无损外挂机制：</strong>
            {isIce ? (
              <>
                会自动在您的 Rime 用户目录生成 <code className="mono" style={{ color: '#38bdf8' }}>rime_ice.extended.dict.yaml</code>，同时导入原版雾凇主词库与您勾选的外挂词库，并通过补丁挂载到主方案。<strong style={{ color: '#34d399' }}>完全不改动原版 rime_ice.dict.yaml 文件</strong>！后续无论是更新拉取方案新版还是覆盖词库，您的自定义扩展词库都绝不冲突、绝不丢失。
              </>
            ) : isWanxiang ? (
              <>
                检测到当前为万象拼音方案：保存部署时会自动读取万象单字声调表（<code className="mono" style={{ color: '#38bdf8' }}>dicts/zi.dict.yaml</code>），将您勾选的无声调中文词条自动转换为带声调格式并生成根目录扁平词典 <code className="mono" style={{ color: '#38bdf8' }}>wx_pack_*.dict.yaml</code>，再通过万象原生 <code className="mono" style={{ color: '#38bdf8' }}>translator/packs</code> 无损挂载（注：万象中文主词典仅接收汉语拼音词条，纯英文词条由 <code className="mono" style={{ color: '#38bdf8' }}>wanxiang_english</code> 处理）。<strong style={{ color: '#34d399' }}>原版无调词库与万象主词典均保持原样不动</strong>，切换回雾凇/白霜等方案也完全兼容。
              </>
            ) : (
              <>
                您导入或新建的自定义词库文件（存放于 <code className="mono" style={{ color: '#38bdf8' }}>custom_dicts/</code> 目录）可直接作为独立词库或挂载项引入当前方案（<code className="mono" style={{ color: '#38bdf8' }}>{mountsInfo?.primary_dict_file || `${selectedSchemaId}.dict.yaml`}</code>）。<strong style={{ color: '#34d399' }}>独立词库与方案底层文件完全隔离</strong>，后续无论方案升级还是词库覆盖，您的自定义词表均安全无虞。
              </>
            )}
          </div>

          {actionNotice && (
            <div
              style={{
                padding: '10px 14px',
                borderRadius: '8px',
                backgroundColor: 'rgba(52, 211, 153, 0.2)',
                border: '1px solid #34d399',
                color: '#34d399',
                fontSize: '13px',
                fontWeight: 600,
                marginBottom: '14px',
              }}
            >
              {actionNotice}
            </div>
          )}

          {/* 外挂词典卡片网格 */}
          {customDicts && customDicts.length > 0 ? (
            <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(320px, 1fr))', gap: '12px' }}>
              {customDicts.map((cd) => (
                <div
                  key={cd.file_name}
                  style={{
                    display: 'flex',
                    flexDirection: 'column',
                    justifyContent: 'space-between',
                    padding: '14px 16px',
                    borderRadius: '10px',
                    backgroundColor: 'var(--bg-tertiary)',
                    border: cd.enabled ? '1px solid #34d399' : '1px solid var(--border)',
                    gap: '10px',
                  }}
                >
                  <div style={{ display: 'flex', alignItems: 'flex-start', justifyContent: 'space-between', gap: '10px' }}>
                    <div>
                      <div style={{ display: 'flex', alignItems: 'center', gap: '6px', marginBottom: '4px' }}>
                        <span className="mono" style={{ fontSize: '13px', fontWeight: 700, color: 'var(--text-main)' }}>
                          {cd.file_name}
                        </span>
                        <span
                          style={{
                            fontSize: '10px',
                            padding: '1px 6px',
                            borderRadius: '4px',
                            backgroundColor: cd.enabled ? 'rgba(52, 211, 153, 0.2)' : 'rgba(148, 163, 184, 0.15)',
                            color: cd.enabled ? '#34d399' : 'var(--text-dim)',
                            fontWeight: 700,
                          }}
                        >
                          {cd.enabled ? '已挂载' : '未挂载'}
                        </span>
                      </div>
                      <div style={{ fontSize: '12px', color: 'var(--text-dim)' }}>
                        {cd.description} · <span className="mono">{cd.size_kb} KB</span>
                      </div>
                    </div>

                    <label className="toggle-switch" style={{ flexShrink: 0 }}>
                      <input
                        type="checkbox"
                        checked={cd.enabled}
                        onChange={(e) => handleToggleCustomDict(cd.name, e.target.checked)}
                      />
                      <span className="slider"></span>
                    </label>
                  </div>

                  <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'flex-end', gap: '6px', borderTop: '1px solid var(--border-light)', paddingTop: '8px' }}>
                    <button
                      type="button"
                      onClick={() => invoke('open_in_explorer', { path: cd.full_path })}
                      style={{
                        display: 'flex',
                        alignItems: 'center',
                        gap: '4px',
                        padding: '3px 8px',
                        borderRadius: '5px',
                        backgroundColor: 'transparent',
                        border: '1px solid var(--border)',
                        color: 'var(--text-muted)',
                        fontSize: '11px',
                        cursor: 'pointer',
                      }}
                      title="在文件管理器中定位"
                    >
                      <FolderOpen size={11} /> 定位
                    </button>
                    <button
                      type="button"
                      onClick={() => invoke('open_file_in_editor', { path: cd.full_path })}
                      style={{
                        display: 'flex',
                        alignItems: 'center',
                        gap: '4px',
                        padding: '3px 8px',
                        borderRadius: '5px',
                        backgroundColor: 'rgba(56, 189, 248, 0.12)',
                        border: '1px solid rgba(56, 189, 248, 0.25)',
                        color: '#38bdf8',
                        fontSize: '11px',
                        fontWeight: 600,
                        cursor: 'pointer',
                      }}
                      title="打开编辑器编辑词条"
                    >
                      <ExternalLink size={11} /> 编辑词条
                    </button>
                    <button
                      type="button"
                      onClick={() => handleDeleteCustomDict(cd.file_name)}
                      style={{
                        display: 'flex',
                        alignItems: 'center',
                        gap: '4px',
                        padding: '3px 8px',
                        borderRadius: '5px',
                        backgroundColor: 'rgba(239, 68, 68, 0.1)',
                        border: '1px solid rgba(239, 68, 68, 0.25)',
                        color: '#ef4444',
                        fontSize: '11px',
                        cursor: 'pointer',
                      }}
                      title="删除此词库"
                    >
                      <Trash2 size={11} /> 删除
                    </button>
                  </div>
                </div>
              ))}
            </div>
          ) : (
            <div
              style={{
                padding: '24px',
                textAlign: 'center',
                borderRadius: '10px',
                backgroundColor: 'var(--bg-tertiary)',
                border: '1px dashed var(--border)',
                color: 'var(--text-muted)',
                fontSize: '13px',
              }}
            >
              <div style={{ marginBottom: '10px' }}>暂未添加任何用户自定义外挂词库。</div>
              <div style={{ display: 'flex', justifyContent: 'center', gap: '10px' }}>
                <button
                  type="button"
                  onClick={handleImportCustomDict}
                  style={{
                    padding: '6px 14px',
                    borderRadius: '6px',
                    backgroundColor: 'rgba(56, 189, 248, 0.15)',
                    border: '1px solid var(--accent)',
                    color: 'var(--accent)',
                    fontSize: '12px',
                    fontWeight: 600,
                    cursor: 'pointer',
                  }}
                >
                  导入新词库
                </button>
                <button
                  type="button"
                  onClick={() => setNewDictModalOpen(true)}
                  style={{
                    padding: '6px 14px',
                    borderRadius: '6px',
                    backgroundColor: 'var(--bg-primary)',
                    border: '1px solid var(--border)',
                    color: 'var(--text-main)',
                    fontSize: '12px',
                    fontWeight: 600,
                    cursor: 'pointer',
                  }}
                >
                  新建词库文件
                </button>
              </div>
            </div>
          )}
        </div>
      </div>

      {/* 词典与词库源文件管理（查看具体位置与直接编辑） */}
      <div className="glass-panel" style={{ padding: '24px', borderRadius: '16px' }}>
        <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: '16px', flexWrap: 'wrap', gap: '12px' }}>
          <div>
            <div style={{ display: 'flex', alignItems: 'center', gap: '10px', fontSize: '17px', fontWeight: 700, color: 'var(--text-main)' }}>
              <BookOpen size={20} color="#38bdf8" />
              <span>词库与词典文件管理（支持定位与直接编辑）</span>
            </div>
            <div style={{ fontSize: '13px', color: 'var(--text-muted)', marginTop: '4px' }}>
              检测到当前安装的词库源文件。可点击“定位文件”在文件管理器中高亮查看，或点击“直接编辑”调出系统默认编辑器。
            </div>
          </div>

          <div style={{ display: 'flex', alignItems: 'center', gap: '8px', flexWrap: 'wrap' }}>
            <button
              type="button"
              onClick={handleImportCustomDict}
              disabled={importing}
              style={{
                display: 'flex',
                alignItems: 'center',
                gap: '6px',
                padding: '8px 14px',
                borderRadius: '8px',
                backgroundColor: 'rgba(56, 189, 248, 0.15)',
                border: '1px solid rgba(56, 189, 248, 0.3)',
                color: '#38bdf8',
                fontSize: '12px',
                fontWeight: 600,
                cursor: importing ? 'not-allowed' : 'pointer',
              }}
            >
              <Download size={14} /> {importing ? '正在选择...' : '导入新词库'}
            </button>

            <button
              type="button"
              onClick={() => setNewDictModalOpen(true)}
              style={{
                display: 'flex',
                alignItems: 'center',
                gap: '6px',
                padding: '8px 14px',
                borderRadius: '8px',
                backgroundColor: 'var(--bg-tertiary)',
                border: '1px solid var(--border)',
                color: 'var(--text-main)',
                fontSize: '12px',
                fontWeight: 600,
                cursor: 'pointer',
              }}
            >
              <Plus size={14} /> 新建词库文件
            </button>

            {userDir && (
              <button
                type="button"
                onClick={() => invoke('open_in_explorer', { path: userDir })}
                style={{
                  display: 'flex',
                  alignItems: 'center',
                  gap: '6px',
                  padding: '8px 14px',
                  borderRadius: '8px',
                  backgroundColor: 'var(--bg-tertiary)',
                  border: '1px solid var(--border)',
                  color: 'var(--accent)',
                  fontSize: '12px',
                  fontWeight: 600,
                  cursor: 'pointer',
                }}
              >
                <FolderOpen size={14} /> 打开用户目录
              </button>
            )}
          </div>
        </div>

        {/* 词库表格 */}
        <div
          style={{
            maxHeight: '380px',
            overflowY: 'auto',
            border: '1px solid var(--border)',
            borderRadius: '12px',
            backgroundColor: 'var(--bg-primary)',
          }}
        >
          <table style={{ width: '100%', borderCollapse: 'collapse', textAlign: 'left', fontSize: '13px' }}>
            <thead>
              <tr style={{ backgroundColor: 'var(--bg-tertiary)', borderBottom: '1px solid var(--border)', color: 'var(--text-muted)' }}>
                <th style={{ padding: '12px 16px', width: '28%', fontWeight: 700 }}>词库文件名</th>
                <th style={{ padding: '12px 16px', width: '42%', fontWeight: 700 }}>说明与相对路径</th>
                <th style={{ padding: '12px 16px', width: '10%', fontWeight: 700, textAlign: 'right' }}>大小</th>
                <th style={{ padding: '12px 16px', width: '20%', fontWeight: 700, textAlign: 'center' }}>操作</th>
              </tr>
            </thead>
            <tbody>
              {(dictFiles || []).map((df) => {
                const matchedCustom = customDicts?.find((c) => c.file_name === df.name);
                const isCustom = df.relative_path.startsWith('custom_dicts/') || !!matchedCustom;
                const isMounted = matchedCustom ? matchedCustom.enabled : false;

                return (
                  <tr key={df.relative_path} style={{ borderBottom: '1px solid var(--border-light)' }}>
                    <td style={{ padding: '10px 16px' }}>
                      <div style={{ display: 'flex', alignItems: 'center', gap: '8px', flexWrap: 'wrap' }}>
                        <FileText size={15} color={isCustom ? '#34d399' : df.is_user_dict ? '#fbbf24' : '#38bdf8'} />
                        <span className="mono" style={{ color: 'var(--text-main)', fontWeight: 600 }}>
                          {df.name}
                        </span>
                        {isCustom && (
                          <span
                            style={{
                              fontSize: '10px',
                              padding: '1px 6px',
                              borderRadius: '4px',
                              backgroundColor: isMounted ? 'rgba(52, 211, 153, 0.2)' : 'rgba(148, 163, 184, 0.2)',
                              color: isMounted ? '#34d399' : 'var(--text-dim)',
                              fontWeight: 700,
                            }}
                          >
                            {isMounted ? '外挂·已挂载' : '外挂·未挂载'}
                          </span>
                        )}
                      </div>
                    </td>
                    <td style={{ padding: '10px 16px' }}>
                      <div style={{ color: 'var(--text-main)', fontWeight: 600 }}>{df.description}</div>
                      <div className="mono" style={{ fontSize: '11px', color: 'var(--text-dim)', marginTop: '2px' }}>
                        {df.relative_path}
                      </div>
                    </td>
                    <td style={{ padding: '10px 16px', textAlign: 'right' }} className="mono">
                      <span style={{ color: 'var(--text-muted)' }}>{df.size_kb} KB</span>
                    </td>
                    <td style={{ padding: '10px 16px', textAlign: 'center' }}>
                      <div style={{ display: 'inline-flex', alignItems: 'center', gap: '8px' }}>
                        <button
                          type="button"
                          onClick={() => invoke('open_in_explorer', { path: df.full_path })}
                          title="在资源管理器中定位并选中此文件"
                          style={{
                            display: 'flex',
                            alignItems: 'center',
                            gap: '4px',
                            padding: '4px 8px',
                            borderRadius: '6px',
                            backgroundColor: 'var(--bg-tertiary)',
                            border: '1px solid var(--border)',
                            color: '#38bdf8',
                            fontSize: '11px',
                            fontWeight: 600,
                            cursor: 'pointer',
                          }}
                        >
                          <FolderOpen size={12} /> 定位
                        </button>
                        <button
                          type="button"
                          onClick={() => invoke('open_file_in_editor', { path: df.full_path })}
                          title="使用系统默认记事本/编辑器直接打开编辑此词库"
                          style={{
                            display: 'flex',
                            alignItems: 'center',
                            gap: '4px',
                            padding: '4px 8px',
                            borderRadius: '6px',
                            backgroundColor: 'rgba(52, 211, 153, 0.12)',
                            border: '1px solid rgba(52, 211, 153, 0.3)',
                            color: '#34d399',
                            fontSize: '11px',
                            fontWeight: 600,
                            cursor: 'pointer',
                          }}
                        >
                          <ExternalLink size={12} /> 直接编辑
                        </button>
                        {isCustom && (
                          <button
                            type="button"
                            onClick={() => handleDeleteCustomDict(df.name)}
                            title="删除此外挂词库"
                            style={{
                              display: 'flex',
                              alignItems: 'center',
                              gap: '4px',
                              padding: '4px 8px',
                              borderRadius: '6px',
                              backgroundColor: 'rgba(239, 68, 68, 0.12)',
                              border: '1px solid rgba(239, 68, 68, 0.3)',
                              color: '#ef4444',
                              fontSize: '11px',
                              fontWeight: 600,
                              cursor: 'pointer',
                            }}
                          >
                            <Trash2 size={12} /> 删除
                          </button>
                        )}
                      </div>
                    </td>
                  </tr>
                );
              })}
              {(!dictFiles || dictFiles.length === 0) && (
                <tr>
                  <td colSpan={4} style={{ padding: '30px', textAlign: 'center', color: '#94a3b8' }}>
                    暂无词库文件，或词库正在扫描中
                  </td>
                </tr>
              )}
            </tbody>
          </table>
        </div>
      </div>
        </>
      )}

      {showSwitches && (
        <>
      {/* 拼音运算与模糊音 */}
      <div className="glass-panel" style={{ padding: '24px', borderRadius: '16px' }}>
        <div style={{ display: 'flex', alignItems: 'center', gap: '10px', fontSize: '17px', fontWeight: 700, color: 'var(--text-main)', marginBottom: '8px' }}>
          <Sparkles size={20} color="#38bdf8" />
          <span>拼音运算与模糊音（Speller Algebra）</span>
        </div>
        <p style={{ fontSize: '13px', color: 'var(--text-muted)', marginBottom: '18px' }}>
          勾选容易读错或混淆的发音规则，自动生成补丁（写入 <span className="mono" style={{ color: '#38bdf8' }}>{selectedSchemaId}.custom.yaml</span>）。
        </p>

        {isNonFullPinyin ? (
          <div style={{ padding: '16px 20px', borderRadius: '12px', backgroundColor: 'rgba(56, 189, 248, 0.08)', border: '1px solid rgba(56, 189, 248, 0.25)', color: 'var(--text-main)', fontSize: '13px', lineHeight: 1.6 }}>
            <div style={{ display: 'flex', alignItems: 'center', gap: '8px', fontWeight: 700, color: '#38bdf8', marginBottom: '6px' }}>
              <span>💡 非全拼方案说明</span>
            </div>
            当前选中的为非全拼方案（如双拼、九键或形码方案：<code className="mono" style={{ color: '#38bdf8' }}>{selectedSchemaId}</code>）。此类方案采用固定的专用键位映射或编码体系，全拼的模糊音正则代数运算法则（如平翘舌、前后鼻音互换等）不适用于此类键位映射，若需模糊音建议在全拼方案（如 rime_ice, rime_frost 等）中体验。
          </div>
        ) : (
          <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(280px, 1fr))', gap: '14px' }}>
            {/* 平翘舌 */}
          <div style={{ padding: '16px', borderRadius: '10px', backgroundColor: 'var(--bg-tertiary)', border: '1px solid var(--border)' }}>
            <div style={{ fontSize: '13px', fontWeight: 700, color: '#38bdf8', marginBottom: '10px' }}>平翘舌互换</div>
            <div style={{ display: 'flex', flexDirection: 'column', gap: '10px' }}>
              <label style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', cursor: 'pointer' }}>
                <span style={{ fontSize: '14px', color: 'var(--text-main)' }}>Z ↔ ZH 互换 (如 早 ↔ 找)</span>
                <input
                  type="checkbox"
                  checked={fuzzy.z_zh}
                  onChange={(e) => updateFuzzy({ z_zh: e.target.checked })}
                  style={{ accentColor: '#38bdf8', width: '18px', height: '18px' }}
                />
              </label>
              <label style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', cursor: 'pointer' }}>
                <span style={{ fontSize: '14px', color: 'var(--text-main)' }}>C ↔ CH 互换 (如 草 ↔ 炒)</span>
                <input
                  type="checkbox"
                  checked={fuzzy.c_ch}
                  onChange={(e) => updateFuzzy({ c_ch: e.target.checked })}
                  style={{ accentColor: '#38bdf8', width: '18px', height: '18px' }}
                />
              </label>
              <label style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', cursor: 'pointer' }}>
                <span style={{ fontSize: '14px', color: 'var(--text-main)' }}>S ↔ SH 互换 (如 三 ↔ 山)</span>
                <input
                  type="checkbox"
                  checked={fuzzy.s_sh}
                  onChange={(e) => updateFuzzy({ s_sh: e.target.checked })}
                  style={{ accentColor: '#38bdf8', width: '18px', height: '18px' }}
                />
              </label>
            </div>
          </div>

          {/* 声母易混 */}
          <div style={{ padding: '16px', borderRadius: '10px', backgroundColor: 'var(--bg-tertiary)', border: '1px solid var(--border)' }}>
            <div style={{ fontSize: '13px', fontWeight: 700, color: '#34d399', marginBottom: '10px' }}>鼻音 / 边音 / 唇齿</div>
            <div style={{ display: 'flex', flexDirection: 'column', gap: '10px' }}>
              <label style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', cursor: 'pointer' }}>
                <span style={{ fontSize: '14px', color: 'var(--text-main)' }}>L ↔ N 互换 (如 蓝 ↔ 南)</span>
                <input
                  type="checkbox"
                  checked={fuzzy.l_n}
                  onChange={(e) => updateFuzzy({ l_n: e.target.checked })}
                  style={{ accentColor: '#34d399', width: '18px', height: '18px' }}
                />
              </label>
              <label style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', cursor: 'pointer' }}>
                <span style={{ fontSize: '14px', color: 'var(--text-main)' }}>F ↔ H 互换 (如 飞 ↔ 灰)</span>
                <input
                  type="checkbox"
                  checked={fuzzy.f_h}
                  onChange={(e) => updateFuzzy({ f_h: e.target.checked })}
                  style={{ accentColor: '#34d399', width: '18px', height: '18px' }}
                />
              </label>
              <label style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', cursor: 'pointer' }}>
                <span style={{ fontSize: '14px', color: 'var(--text-main)' }}>L ↔ R 互换 (如 乐 ↔ 热)</span>
                <input
                  type="checkbox"
                  checked={fuzzy.l_r}
                  onChange={(e) => updateFuzzy({ l_r: e.target.checked })}
                  style={{ accentColor: '#34d399', width: '18px', height: '18px' }}
                />
              </label>
            </div>
          </div>

          {/* 前后鼻音 */}
          <div style={{ padding: '16px', borderRadius: '10px', backgroundColor: 'var(--bg-tertiary)', border: '1px solid var(--border)' }}>
            <div style={{ fontSize: '13px', fontWeight: 700, color: '#fbbf24', marginBottom: '10px' }}>前后鼻音互换</div>
            <div style={{ display: 'flex', flexDirection: 'column', gap: '10px' }}>
              <label style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', cursor: 'pointer' }}>
                <span style={{ fontSize: '14px', color: 'var(--text-main)' }}>AN ↔ ANG (如 班 ↔ 帮)</span>
                <input
                  type="checkbox"
                  checked={fuzzy.an_ang}
                  onChange={(e) => updateFuzzy({ an_ang: e.target.checked })}
                  style={{ accentColor: '#fbbf24', width: '18px', height: '18px' }}
                />
              </label>
              <label style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', cursor: 'pointer' }}>
                <span style={{ fontSize: '14px', color: 'var(--text-main)' }}>EN ↔ ENG (如 奔 ↔ 崩)</span>
                <input
                  type="checkbox"
                  checked={fuzzy.en_eng}
                  onChange={(e) => updateFuzzy({ en_eng: e.target.checked })}
                  style={{ accentColor: '#fbbf24', width: '18px', height: '18px' }}
                />
              </label>
              <label style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', cursor: 'pointer' }}>
                <span style={{ fontSize: '14px', color: 'var(--text-main)' }}>IN ↔ ING (如 宾 ↔ 兵)</span>
                <input
                  type="checkbox"
                  checked={fuzzy.in_ing}
                  onChange={(e) => updateFuzzy({ in_ing: e.target.checked })}
                  style={{ accentColor: '#fbbf24', width: '18px', height: '18px' }}
                />
              </label>
            </div>
          </div>

          {/* 容错与复合韵母 */}
          <div style={{ padding: '16px', borderRadius: '10px', backgroundColor: 'var(--bg-tertiary)', border: '1px solid var(--border)' }}>
            <div style={{ fontSize: '13px', fontWeight: 700, color: '#c084fc', marginBottom: '10px' }}>复合韵母与常见纠错</div>
            <div style={{ display: 'flex', flexDirection: 'column', gap: '10px' }}>
              <label style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', cursor: 'pointer' }}>
                <span style={{ fontSize: '14px', color: 'var(--text-main)' }}>IAN ↔ IANG (如 边 ↔ 扁)</span>
                <input
                  type="checkbox"
                  checked={fuzzy.ian_iang}
                  onChange={(e) => updateFuzzy({ ian_iang: e.target.checked })}
                  style={{ accentColor: '#c084fc', width: '18px', height: '18px' }}
                />
              </label>
              <label style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', cursor: 'pointer' }}>
                <span style={{ fontSize: '14px', color: 'var(--text-main)' }}>UAN ↔ UANG (如 关 ↔ 光)</span>
                <input
                  type="checkbox"
                  checked={fuzzy.uan_uang}
                  onChange={(e) => updateFuzzy({ uan_uang: e.target.checked })}
                  style={{ accentColor: '#c084fc', width: '18px', height: '18px' }}
                />
              </label>
              <label style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', cursor: 'pointer' }}>
                <span style={{ fontSize: '14px', color: 'var(--text-main)' }}>常见拼写纠错 (uen→un, on→ong)</span>
                <input
                  type="checkbox"
                  checked={fuzzy.common_typos}
                  onChange={(e) => updateFuzzy({ common_typos: e.target.checked })}
                  style={{ accentColor: '#c084fc', width: '18px', height: '18px' }}
                />
              </label>
            </div>
          </div>
        </div>
        )}
      </div>

      {/* 词典释义滤镜 (Lua) - 雾凇拼音与双拼方案均可用 */}
      {isIce && (
        <div className="glass-panel" style={{ padding: '24px', borderRadius: '16px' }}>
          <div style={{ display: 'flex', alignItems: 'center', gap: '10px', fontSize: '17px', fontWeight: 700, color: 'var(--text-main)', marginBottom: '8px' }}>
            <BookMarked size={20} color="#34d399" />
            <span>中英日词典释义滤镜（Lua 增强）</span>
          </div>
          <p style={{ fontSize: '13px', color: 'var(--text-muted)', marginBottom: '14px' }}>
            在候选框右侧展示汉译英（CC-CEDICT）、汉译日（青简日语释义表，与中译英互斥）或英译汉（ECDICT）词条释义。
          </p>
          {Boolean(toggles.spelling_hints) && (
            <div style={{ marginBottom: '16px', padding: '10px 14px', borderRadius: '10px', backgroundColor: 'rgba(251, 191, 36, 0.12)', border: '1px solid rgba(251, 191, 36, 0.3)', color: '#fbbf24', fontSize: '12px', display: 'flex', alignItems: 'center', gap: '8px' }}>
              <span>⚠️ 当前已开启「候选词旁显示拼音」，由于两者共用候选词注释槽位，词典释义已自动保持互斥关闭状态。如需启用释义，请打开下方开关（将自动关闭拼音标注）。</span>
            </div>
          )}

          <div style={{ display: 'grid', gridTemplateColumns: 'repeat(2, minmax(0, 1fr))', gap: '14px', alignItems: 'stretch' }}>
            {/* 左上：中文候选释义方向（关闭 / 中→英 / 中→日 三选一分段开关） */}
            <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', flexWrap: 'wrap', gap: '12px', padding: '14px 16px', borderRadius: '10px', backgroundColor: 'var(--bg-tertiary)', border: '1px solid var(--border)', minWidth: 0 }}>
              <div style={{ minWidth: 0 }}>
                <div style={{ fontSize: '14px', fontWeight: 700, color: 'var(--text-main)', marginBottom: '2px' }}>中文候选释义</div>
                <div style={{ fontSize: '12px', color: 'var(--text-dim)' }}>打汉字时展示英文或日语（互斥）</div>
              </div>
              <div
                style={{
                  display: 'inline-flex',
                  padding: '3px',
                  borderRadius: '8px',
                  backgroundColor: 'var(--bg-primary)',
                  border: '1px solid var(--border)',
                  gap: '2px',
                  flexShrink: 0,
                }}
              >
                {[
                  { id: 'off', label: '关闭', color: 'var(--text-main)', bg: 'var(--bg-elevated)' },
                  { id: 'en', label: '中→英', color: '#38bdf8', bg: 'rgba(56, 189, 248, 0.2)' },
                  { id: 'ja', label: '中→日', color: '#fb923c', bg: 'rgba(251, 146, 60, 0.2)' },
                ].map((opt) => {
                  const activeMode = toggles.dict_comment_chinese_to_japanese
                    ? 'ja'
                    : toggles.dict_comment_chinese_to_english
                      ? 'en'
                      : 'off';
                  const isActive = activeMode === opt.id;
                  return (
                    <button
                      key={opt.id}
                      type="button"
                      onClick={() =>
                        updateToggles({
                          dict_comment_chinese_to_english: opt.id === 'en',
                          dict_comment_chinese_to_japanese: opt.id === 'ja',
                        })
                      }
                      style={{
                        padding: '5px 12px',
                        borderRadius: '6px',
                        border: 'none',
                        fontSize: '12px',
                        fontWeight: isActive ? 700 : 500,
                        cursor: 'pointer',
                        backgroundColor: isActive ? opt.bg : 'transparent',
                        color: isActive ? opt.color : 'var(--text-dim)',
                        whiteSpace: 'nowrap',
                        transition: 'all 0.15s ease',
                      }}
                    >
                      {opt.label}
                    </button>
                  );
                })}
              </div>
            </div>

            {/* 右上：英文 → 中文释义 */}
            <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', gap: '12px', padding: '14px 16px', borderRadius: '10px', backgroundColor: 'var(--bg-tertiary)', border: '1px solid var(--border)', minWidth: 0 }}>
              <div style={{ minWidth: 0 }}>
                <div style={{ fontSize: '14px', fontWeight: 700, color: 'var(--text-main)', marginBottom: '2px' }}>英文 → 中文释义</div>
                <div style={{ fontSize: '12px', color: 'var(--text-dim)' }}>打英文单词候选时展示对应中文含义</div>
              </div>
              <label className="toggle-switch" style={{ flexShrink: 0 }}>
                <input
                  type="checkbox"
                  checked={toggles.dict_comment_english_to_chinese}
                  onChange={(e) => updateToggles({ dict_comment_english_to_chinese: e.target.checked })}
                />
                <span className="slider"></span>
              </label>
            </div>

            {/* 左下：单条候选显示最大释义项数 */}
            <div style={{ display: 'flex', flexDirection: 'column', justifyContent: 'center', padding: '14px 16px', borderRadius: '10px', backgroundColor: 'var(--bg-tertiary)', border: '1px solid var(--border)', minWidth: 0 }}>
              <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: '8px', marginBottom: '8px' }}>
                <span style={{ fontSize: '13px', color: 'var(--text-muted)' }}>单条候选显示最大释义项数</span>
                <span style={{ fontSize: '14px', color: '#34d399', fontWeight: 700, flexShrink: 0 }}>{toggles.dict_comment_max_defs} 项</span>
              </div>
              <input
                type="range"
                min="1"
                max="5"
                value={toggles.dict_comment_max_defs}
                onChange={(e) => updateToggles({ dict_comment_max_defs: parseInt(e.target.value) || 2 })}
                style={{ width: '100%', accentColor: '#34d399', cursor: 'pointer' }}
              />
            </div>

            {/* 右下：释义文字最大字符上限 */}
            <div style={{ display: 'flex', flexDirection: 'column', justifyContent: 'center', padding: '14px 16px', borderRadius: '10px', backgroundColor: 'var(--bg-tertiary)', border: '1px solid var(--border)', minWidth: 0 }}>
              <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', gap: '8px', marginBottom: '8px' }}>
                <span style={{ fontSize: '13px', color: 'var(--text-muted)' }}>释义文字最大字符上限</span>
                <span style={{ fontSize: '14px', color: '#34d399', fontWeight: 700, flexShrink: 0 }}>{toggles.dict_comment_max_length} 字</span>
              </div>
              <input
                type="range"
                min="20"
                max="80"
                step="5"
                value={toggles.dict_comment_max_length}
                onChange={(e) => updateToggles({ dict_comment_max_length: parseInt(e.target.value) || 50 })}
                style={{ width: '100%', accentColor: '#34d399', cursor: 'pointer' }}
              />
            </div>
          </div>
        </div>
      )}

      {/* Emoji、反查及 Markdown 居中 */}
      <div className="glass-panel" style={{ padding: '24px', borderRadius: '16px' }}>
        <div style={{ display: 'flex', alignItems: 'center', gap: '10px', fontSize: '17px', fontWeight: 700, color: 'var(--text-main)', marginBottom: '16px' }}>
          <Smile size={20} color="#fbbf24" />
          <span>输入特性与反查扩展</span>
        </div>

        <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(320px, 1fr))', gap: '14px' }}>
          {/* 候选词旁显示拼音 (注音提示) */}
          <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', padding: '14px 16px', borderRadius: '10px', backgroundColor: 'var(--bg-tertiary)', border: toggles.spelling_hints ? '1px solid #38bdf8' : '1px solid var(--border)', gap: '12px', minWidth: 0, overflow: 'hidden' }}>
            <div style={{ display: 'flex', alignItems: 'center', gap: '12px', flex: 1, minWidth: 0 }}>
              <div style={{ padding: '8px', borderRadius: '8px', backgroundColor: 'rgba(56, 189, 248, 0.15)', color: '#38bdf8', flexShrink: 0 }}>
                <Languages size={18} />
              </div>
              <div style={{ flex: 1, minWidth: 0 }}>
                <div style={{ display: 'flex', alignItems: 'center', gap: '8px', flexWrap: 'wrap', marginBottom: '3px' }}>
                  <span style={{ fontSize: '14px', fontWeight: 700, color: 'var(--text-main)' }}>候选词旁显示拼音 (注音提示)</span>
                  <span
                    style={{
                      fontSize: '11px',
                      fontWeight: 700,
                      padding: '2px 7px',
                      borderRadius: '4px',
                      whiteSpace: 'nowrap',
                      flexShrink: 0,
                      backgroundColor: toggles.spelling_hints ? 'rgba(56, 189, 248, 0.2)' : 'rgba(239, 68, 68, 0.15)',
                      color: toggles.spelling_hints ? '#38bdf8' : '#f87171',
                    }}
                  >
                    {toggles.spelling_hints ? '已开启' : '已关闭'}
                  </span>
                  <span
                    style={{
                      fontSize: '10px',
                      fontWeight: 600,
                      padding: '1px 6px',
                      borderRadius: '4px',
                      whiteSpace: 'nowrap',
                      flexShrink: 0,
                      backgroundColor: 'rgba(251, 191, 36, 0.12)',
                      color: '#fbbf24',
                    }}
                  >
                    与中英文释义互斥
                  </span>
                </div>
                <div style={{ fontSize: '12px', color: 'var(--text-dim)' }}>
                  {isMint
                    ? '在候选词右侧实时标注全拼音标（薄荷拼音支持带调音标，开启后同步在输入编码区呈现优雅带调拼音）。'
                    : '在候选词右侧实时标注对应的全拼音标（如 雾凇 [wù sōng]）。开启时将自动互斥关闭中英文释义。'}
                </div>
              </div>
            </div>
            <label className="toggle-switch" style={{ flexShrink: 0 }}>
              <input
                type="checkbox"
                checked={Boolean(toggles.spelling_hints)}
                onChange={(e) => {
                  const val = e.target.checked;
                  updateToggles({
                    spelling_hints: val,
                    ...(isMint ? { tone_display: val } : {}),
                  });
                }}
              />
              <span className="slider"></span>
            </label>
          </div>

          {/* 简繁切换 */}
          <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', padding: '14px 16px', borderRadius: '10px', backgroundColor: 'var(--bg-tertiary)', border: toggles.traditionalization ? '1px solid #a78bfa' : '1px solid var(--border)', gap: '12px', minWidth: 0, overflow: 'hidden' }}>
            <div style={{ display: 'flex', alignItems: 'center', gap: '12px', flex: 1, minWidth: 0 }}>
              <div style={{ padding: '8px', borderRadius: '8px', backgroundColor: 'rgba(167, 139, 250, 0.15)', color: '#c084fc', flexShrink: 0 }}>
                <Languages size={18} />
              </div>
              <div style={{ flex: 1, minWidth: 0 }}>
                <div style={{ display: 'flex', alignItems: 'center', gap: '8px', flexWrap: 'wrap', marginBottom: '3px' }}>
                  <span style={{ fontSize: '14px', fontWeight: 700, color: 'var(--text-main)' }}>简繁体输出切换</span>
                  <span
                    style={{
                      fontSize: '11px',
                      fontWeight: 700,
                      padding: '2px 7px',
                      borderRadius: '4px',
                      backgroundColor: toggles.traditionalization ? 'rgba(192, 132, 252, 0.2)' : 'rgba(56, 189, 248, 0.15)',
                      color: toggles.traditionalization ? '#c084fc' : '#38bdf8',
                    }}
                  >
                    当前: {toggles.traditionalization ? '繁体中文' : '简体中文'}
                  </span>
                </div>
                <div style={{ fontSize: '12px', color: 'var(--text-dim)' }}>
                  开：输出繁体字 / 关：输出简体字（Ctrl+Shift+4）
                </div>
              </div>
            </div>
            <label className="toggle-switch" style={{ flexShrink: 0 }}>
              <input
                type="checkbox"
                checked={toggles.traditionalization}
                onChange={(e) => updateToggles({ traditionalization: e.target.checked })}
              />
              <span className="slider"></span>
            </label>
          </div>

          {/* 半角 / 全角 */}
          <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', padding: '14px 16px', borderRadius: '10px', backgroundColor: 'var(--bg-tertiary)', border: toggles.full_shape ? '1px solid #38bdf8' : '1px solid var(--border)', gap: '12px', minWidth: 0, overflow: 'hidden' }}>
            <div style={{ display: 'flex', alignItems: 'center', gap: '12px', flex: 1, minWidth: 0 }}>
              <div style={{ padding: '8px', borderRadius: '8px', backgroundColor: 'rgba(56, 189, 248, 0.15)', color: '#38bdf8', flexShrink: 0 }}>
                <Type size={18} />
              </div>
              <div style={{ flex: 1, minWidth: 0 }}>
                <div style={{ display: 'flex', alignItems: 'center', gap: '8px', flexWrap: 'wrap', marginBottom: '3px' }}>
                  <span style={{ fontSize: '14px', fontWeight: 700, color: 'var(--text-main)' }}>全角 / 半角符号</span>
                  <span
                    style={{
                      fontSize: '11px',
                      fontWeight: 700,
                      padding: '2px 7px',
                      borderRadius: '4px',
                      backgroundColor: toggles.full_shape ? 'rgba(245, 158, 11, 0.2)' : 'rgba(56, 189, 248, 0.15)',
                      color: toggles.full_shape ? '#fbbf24' : '#38bdf8',
                    }}
                  >
                    当前: {toggles.full_shape ? '全角字符' : '半角字符'}
                  </span>
                </div>
                <div style={{ fontSize: '12px', color: 'var(--text-dim)' }}>
                  开：英数字双倍宽 / 关：标准单字宽（Shift+Space）
                </div>
              </div>
            </div>
            <label className="toggle-switch" style={{ flexShrink: 0 }}>
              <input
                type="checkbox"
                checked={toggles.full_shape}
                onChange={(e) => updateToggles({ full_shape: e.target.checked })}
              />
              <span className="slider"></span>
            </label>
          </div>

          {/* 中英文标点 */}
          <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', padding: '14px 16px', borderRadius: '10px', backgroundColor: 'var(--bg-tertiary)', border: toggles.ascii_punct ? '1px solid #34d399' : '1px solid var(--border)', gap: '12px', minWidth: 0, overflow: 'hidden' }}>
            <div style={{ display: 'flex', alignItems: 'center', gap: '12px', flex: 1, minWidth: 0 }}>
              <div style={{ padding: '8px', borderRadius: '8px', backgroundColor: 'rgba(52, 211, 153, 0.15)', color: '#34d399', flexShrink: 0 }}>
                <Quote size={18} />
              </div>
              <div style={{ flex: 1, minWidth: 0 }}>
                <div style={{ display: 'flex', alignItems: 'center', gap: '8px', flexWrap: 'wrap', marginBottom: '3px' }}>
                  <span style={{ fontSize: '14px', fontWeight: 700, color: 'var(--text-main)' }}>中英文标点模式</span>
                  <span
                    style={{
                      fontSize: '11px',
                      fontWeight: 700,
                      padding: '2px 7px',
                      borderRadius: '4px',
                      backgroundColor: toggles.ascii_punct ? 'rgba(245, 158, 11, 0.2)' : 'rgba(52, 211, 153, 0.15)',
                      color: toggles.ascii_punct ? '#fbbf24' : '#34d399',
                    }}
                  >
                    当前: {toggles.ascii_punct ? '英文标点 (, .)' : '中文标点 (，。)'}
                  </span>
                </div>
                <div style={{ fontSize: '12px', color: 'var(--text-dim)' }}>
                  开：输出半角英文标点 / 关：全角中文标点（Ctrl+.）
                </div>
              </div>
            </div>
            <label className="toggle-switch" style={{ flexShrink: 0 }}>
              <input
                type="checkbox"
                checked={toggles.ascii_punct}
                onChange={(e) => updateToggles({ ascii_punct: e.target.checked })}
              />
              <span className="slider"></span>
            </label>
          </div>

          {/* 词组 / 单字模式 (雾凇 / 白霜 / 万象) */}
          {(isIce || isFrost || isWanxiang) && (
            <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', padding: '14px 16px', borderRadius: '10px', backgroundColor: 'var(--bg-tertiary)', border: toggles.search_single_char ? '1px solid #fbbf24' : '1px solid var(--border)', gap: '12px' }}>
              <div style={{ display: 'flex', alignItems: 'center', gap: '12px' }}>
                <div style={{ padding: '8px', borderRadius: '8px', backgroundColor: 'rgba(251, 191, 36, 0.15)', color: '#fbbf24', flexShrink: 0 }}>
                  <Sparkles size={18} />
                </div>
                <div>
                  <div style={{ display: 'flex', alignItems: 'center', gap: '8px', flexWrap: 'wrap', marginBottom: '3px' }}>
                    <span style={{ fontSize: '14px', fontWeight: 700, color: 'var(--text-main)', whiteSpace: 'nowrap' }}>单字 / 词组输入</span>
                    <span
                      style={{
                        fontSize: '11px',
                        fontWeight: 700,
                        padding: '2px 7px',
                        borderRadius: '4px',
                        whiteSpace: 'nowrap',
                        flexShrink: 0,
                        backgroundColor: toggles.search_single_char ? 'rgba(251, 191, 36, 0.2)' : 'rgba(56, 189, 248, 0.15)',
                        color: toggles.search_single_char ? '#fbbf24' : '#38bdf8',
                      }}
                    >
                      当前: {toggles.search_single_char ? '单字检索优先' : '词组连续输入'}
                    </span>
                  </div>
                  <div style={{ fontSize: '12px', color: 'var(--text-dim)' }}>
                    开：单字排前查生僻字 / 关：词组连打优先（推荐）
                  </div>
                </div>
              </div>
              <label className="toggle-switch" style={{ flexShrink: 0 }}>
                <input
                  type="checkbox"
                  checked={toggles.search_single_char}
                  onChange={(e) => updateToggles({ search_single_char: e.target.checked })}
                />
                <span className="slider"></span>
              </label>
            </div>
          )}

          {/* Emoji 候选 (全方案通用) */}
          <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', padding: '14px 16px', borderRadius: '10px', backgroundColor: 'var(--bg-tertiary)', border: toggles.emoji ? '1px solid #f472b6' : '1px solid var(--border)', gap: '12px' }}>
            <div style={{ display: 'flex', alignItems: 'center', gap: '12px' }}>
              <div style={{ padding: '8px', borderRadius: '8px', backgroundColor: 'rgba(244, 114, 182, 0.15)', color: '#f472b6', flexShrink: 0 }}>
                <Smile size={18} />
              </div>
              <div>
                <div style={{ display: 'flex', alignItems: 'center', gap: '8px', flexWrap: 'wrap', marginBottom: '3px' }}>
                  <span style={{ fontSize: '14px', fontWeight: 700, color: 'var(--text-main)', whiteSpace: 'nowrap' }}>Emoji 表情联想</span>
                  <span
                    style={{
                      fontSize: '11px',
                      fontWeight: 700,
                      padding: '2px 7px',
                      borderRadius: '4px',
                      whiteSpace: 'nowrap',
                      flexShrink: 0,
                      backgroundColor: toggles.emoji ? 'rgba(244, 114, 182, 0.2)' : 'rgba(148, 163, 184, 0.15)',
                      color: toggles.emoji ? '#f472b6' : 'var(--text-dim)',
                    }}
                  >
                    当前: {toggles.emoji ? '已开启' : '已关闭'}
                  </span>
                </div>
                <div style={{ fontSize: '12px', color: 'var(--text-dim)' }}>
                  开：打拼音联想 Emoji / 关：纯汉字候选
                </div>
              </div>
            </div>
            <label className="toggle-switch" style={{ flexShrink: 0 }}>
              <input
                type="checkbox"
                checked={toggles.emoji}
                onChange={(e) => updateToggles({ emoji: e.target.checked })}
              />
              <span className="slider"></span>
            </label>
          </div>

          {/* 部件拆字反查 (雾凇 / 薄荷 / 白霜) */}
          {(isIce || isMint || isFrost) && (
            <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', padding: '14px 16px', borderRadius: '10px', backgroundColor: 'var(--bg-tertiary)', border: '1px solid var(--border)' }}>
              <div>
                <div style={{ fontSize: '14px', fontWeight: 700, color: 'var(--text-main)' }}>部件拆字反查 (radical_pinyin)</div>
                <div style={{ fontSize: '12px', color: 'var(--text-dim)', marginTop: '2px' }}>通过拆分部首输入生僻字（输入 u 引导）</div>
              </div>
              <label className="toggle-switch">
                <input
                  type="checkbox"
                  checked={toggles.enable_radical_pinyin}
                  onChange={(e) => updateToggles({ enable_radical_pinyin: e.target.checked })}
                />
                <span className="slider"></span>
              </label>
            </div>
          )}

          {/* 英文混输补全 (雾凇 / 薄荷 / 白霜) */}
          {(isIce || isMint || isFrost) && (
            <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', padding: '14px 16px', borderRadius: '10px', backgroundColor: 'var(--bg-tertiary)', border: '1px solid var(--border)' }}>
              <div>
                <div style={{ fontSize: '14px', fontWeight: 700, color: 'var(--text-main)' }}>英文混输补全 (melt_eng)</div>
                <div style={{ fontSize: '12px', color: 'var(--text-dim)', marginTop: '2px' }}>无需切换模式，直接打英文单词并联想</div>
              </div>
              <label className="toggle-switch">
                <input
                  type="checkbox"
                  checked={toggles.enable_melt_eng}
                  onChange={(e) => updateToggles({ enable_melt_eng: e.target.checked })}
                />
                <span className="slider"></span>
              </label>
            </div>
          )}

          {/* 英语派生规则 (全长度英文匹配 / 4字母派生限制) */}
          {(isIce || isMint || isFrost || selectedSchemaId === 'melt_eng') && (
            <div
              style={{
                display: 'flex',
                alignItems: 'center',
                justifyContent: 'space-between',
                padding: '14px 16px',
                borderRadius: '10px',
                backgroundColor: 'var(--bg-tertiary)',
                border: toggles.melt_eng_all_case ? '1px solid #38bdf8' : '1px solid var(--border)',
                transition: 'all 0.2s ease',
              }}
            >
              <div>
                <div style={{ display: 'flex', alignItems: 'center', gap: '8px', marginBottom: '3px' }}>
                  <span style={{ fontSize: '14px', fontWeight: 700, color: 'var(--text-main)' }}>英语派生规则</span>
                  {toggles.melt_eng_all_case ? (
                    <span
                      style={{
                        fontSize: '11px',
                        padding: '1px 6px',
                        borderRadius: '4px',
                        backgroundColor: 'rgba(56, 189, 248, 0.15)',
                        color: '#38bdf8',
                        border: '1px solid rgba(56, 189, 248, 0.3)',
                      }}
                    >
                      全长度匹配 (apk ➔ APK)
                    </span>
                  ) : (
                    <span
                      style={{
                        fontSize: '11px',
                        padding: '1px 6px',
                        borderRadius: '4px',
                        backgroundColor: 'var(--bg-elevated)',
                        color: 'var(--text-dim)',
                        border: '1px solid var(--border)',
                      }}
                    >
                      ≥4字母派生 (防简拼重码)
                    </span>
                  )}
                </div>
                <div style={{ fontSize: '12px', color: 'var(--text-dim)', lineHeight: '1.4' }}>
                  {toggles.melt_eng_all_case
                    ? '开启任意长度英文大小写不敏感匹配 (derive/^.+$/\\L$0/)，支持 2~3 字母缩写如 apk ➔ APK、mac ➔ Mac'
                    : '仅 4 个字母及以上派生全小写 (derive/^.{4,}$/\\L$0/，雾凇新版规范)，避免 1~3 字母与拼音简拼重码'}
                </div>
              </div>
              <label className="toggle-switch" style={{ flexShrink: 0, marginLeft: '12px' }}>
                <input
                  type="checkbox"
                  checked={Boolean(toggles.melt_eng_all_case)}
                  onChange={(e) => updateToggles({ melt_eng_all_case: e.target.checked })}
                />
                <span className="slider"></span>
              </label>
            </div>
          )}



          {/* 中英互译模式 (白霜拼音 / 万象拼音) */}
          {(isFrost || isWanxiang) && (
            <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', padding: '14px 16px', borderRadius: '10px', backgroundColor: 'var(--bg-tertiary)', border: toggles.chinese_english ? '1px solid #38bdf8' : '1px solid var(--border)', gap: '12px' }}>
              <div>
                <div style={{ display: 'flex', alignItems: 'center', gap: '8px', flexWrap: 'wrap', marginBottom: '3px' }}>
                  <span style={{ fontSize: '14px', fontWeight: 700, color: 'var(--text-main)' }}>
                    {isWanxiang ? '英译中释义 (english_chinese)' : '中英互译模式 (chinese_english)'}
                  </span>
                  <span
                    style={{
                      fontSize: '11px',
                      fontWeight: 700,
                      padding: '2px 7px',
                      borderRadius: '4px',
                      backgroundColor: toggles.chinese_english ? 'rgba(56, 189, 248, 0.2)' : 'rgba(148, 163, 184, 0.15)',
                      color: toggles.chinese_english ? '#38bdf8' : 'var(--text-dim)',
                    }}
                  >
                    {toggles.chinese_english ? (isWanxiang ? '英译中开' : '翻译开') : '翻译关'}
                  </span>
                </div>
                <div style={{ fontSize: '12px', color: 'var(--text-dim)' }}>
                  {isWanxiang
                    ? '万象拼音内置功能：输入英文单词（如 hello、apple）时，在英文候选旁显示中文释义（输入中文时不会显示英文翻译，可通过 Ctrl+E 临时切换）'
                    : '通过 OpenCC 词典在候选词中直接展示中英文互译释义（开启时自动互斥关闭候选词旁拼音标注）'}
                </div>
              </div>
              <label className="toggle-switch" style={{ flexShrink: 0 }}>
                <input
                  type="checkbox"
                  checked={Boolean(toggles.chinese_english)}
                  onChange={(e) => updateToggles({ chinese_english: e.target.checked })}
                />
                <span className="slider"></span>
              </label>
            </div>
          )}

          {/* 火星文输出模式 (白霜拼音) */}
          {isFrost && (
            <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', padding: '14px 16px', borderRadius: '10px', backgroundColor: 'var(--bg-tertiary)', border: toggles.mars ? '1px solid #f472b6' : '1px solid var(--border)' }}>
              <div>
                <div style={{ display: 'flex', alignItems: 'center', gap: '8px', marginBottom: '3px' }}>
                  <span style={{ fontSize: '14px', fontWeight: 700, color: 'var(--text-main)' }}>火星文输出模式 (mars)</span>
                </div>
                <div style={{ fontSize: '12px', color: 'var(--text-dim)' }}>打字直接输出非主流火星文字符</div>
              </div>
              <label className="toggle-switch">
                <input
                  type="checkbox"
                  checked={Boolean(toggles.mars)}
                  onChange={(e) => updateToggles({ mars: e.target.checked })}
                />
                <span className="slider"></span>
              </label>
            </div>
          )}

          {/* 墨奇拆字字根提示 (白霜拼音) */}
          {isFrost && (
            <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', padding: '14px 16px', borderRadius: '10px', backgroundColor: 'var(--bg-tertiary)', border: toggles.chaifen ? '1px solid #fbbf24' : '1px solid var(--border)' }}>
              <div>
                <div style={{ display: 'flex', alignItems: 'center', gap: '8px', marginBottom: '3px' }}>
                  <span style={{ fontSize: '14px', fontWeight: 700, color: 'var(--text-main)' }}>墨奇拆分字根提示 (chaifen)</span>
                </div>
                <div style={{ fontSize: '12px', color: 'var(--text-dim)' }}>候选词右侧显示汉字的拆分偏旁与墨奇字根说明</div>
              </div>
              <label className="toggle-switch">
                <input
                  type="checkbox"
                  checked={Boolean(toggles.chaifen)}
                  onChange={(e) => updateToggles({ chaifen: e.target.checked })}
                />
                <span className="slider"></span>
              </label>
            </div>
          )}

          {/* 高频候选置顶 (白霜拼音) */}
          {isFrost && (
            <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', padding: '14px 16px', borderRadius: '10px', backgroundColor: 'var(--bg-tertiary)', border: toggles.pin_cand ? '1px solid #34d399' : '1px solid var(--border)' }}>
              <div>
                <div style={{ display: 'flex', alignItems: 'center', gap: '8px', marginBottom: '3px' }}>
                  <span style={{ fontSize: '14px', fontWeight: 700, color: 'var(--text-main)' }}>高频候选置顶 (pin_cand)</span>
                </div>
                <div style={{ fontSize: '12px', color: 'var(--text-dim)' }}>智能置顶用户最高频输入的候选词</div>
              </div>
              <label className="toggle-switch">
                <input
                  type="checkbox"
                  checked={Boolean(toggles.pin_cand)}
                  onChange={(e) => updateToggles({ pin_cand: e.target.checked })}
                />
                <span className="slider"></span>
              </label>
            </div>
          )}

          {/* 超级实时数据提示 (万象拼音) */}
          {isWanxiang && (
            <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', padding: '14px 16px', borderRadius: '10px', backgroundColor: 'var(--bg-tertiary)', border: toggles.super_tips ? '1px solid #38bdf8' : '1px solid var(--border)' }}>
              <div>
                <div style={{ display: 'flex', alignItems: 'center', gap: '8px', marginBottom: '3px' }}>
                  <span style={{ fontSize: '14px', fontWeight: 700, color: 'var(--text-main)' }}>超级实时数据提示 (super_tips)</span>
                </div>
                <div style={{ fontSize: '12px', color: 'var(--text-dim)' }}>编码区右侧显示表情、翻译、车牌、符号等实时关联提示</div>
              </div>
              <label className="toggle-switch">
                <input
                  type="checkbox"
                  checked={Boolean(toggles.super_tips)}
                  onChange={(e) => updateToggles({ super_tips: e.target.checked })}
                />
                <span className="slider"></span>
              </label>
            </div>
          )}

          {/* 公共简码模式 (万象拼音) */}
          {isWanxiang && (
            <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', padding: '14px 16px', borderRadius: '10px', backgroundColor: 'var(--bg-tertiary)', border: toggles.abbrev ? '1px solid #34d399' : '1px solid var(--border)' }}>
              <div>
                <div style={{ display: 'flex', alignItems: 'center', gap: '8px', marginBottom: '3px' }}>
                  <span style={{ fontSize: '14px', fontWeight: 700, color: 'var(--text-main)' }}>公共简码加速匹配 (abbrev)</span>
                </div>
                <div style={{ fontSize: '12px', color: 'var(--text-dim)' }}>开启公共简码加速匹配，极速打出高频短语</div>
              </div>
              <label className="toggle-switch">
                <input
                  type="checkbox"
                  checked={Boolean(toggles.abbrev)}
                  onChange={(e) => updateToggles({ abbrev: e.target.checked })}
                />
                <span className="slider"></span>
              </label>
            </div>
          )}

          {/* 字符集过滤 (万象拼音: 8105通规 / 全字表) */}
          {isWanxiang && (
            <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', padding: '14px 16px', borderRadius: '10px', backgroundColor: 'var(--bg-tertiary)', border: toggles.charset_filter ? '1px solid #38bdf8' : '1px solid var(--border)' }}>
              <div>
                <div style={{ display: 'flex', alignItems: 'center', gap: '8px', flexWrap: 'wrap', marginBottom: '3px' }}>
                  <span style={{ fontSize: '14px', fontWeight: 700, color: 'var(--text-main)', whiteSpace: 'nowrap' }}>字符集过滤 (charset_filter)</span>
                  <span
                    style={{
                      fontSize: '11px',
                      fontWeight: 700,
                      padding: '2px 7px',
                      borderRadius: '4px',
                      whiteSpace: 'nowrap',
                      backgroundColor: toggles.charset_filter ? 'rgba(56, 189, 248, 0.2)' : 'rgba(148, 163, 184, 0.15)',
                      color: toggles.charset_filter ? '#38bdf8' : 'var(--text-dim)',
                    }}
                  >
                    当前: {toggles.charset_filter ? '8105 通规常用 (小字集)' : '全字集 (大字表)'}
                  </span>
                </div>
                <div style={{ fontSize: '12px', color: 'var(--text-dim)' }}>
                  开：开启字符集过滤，仅限 8105 通用规范字（支持 Ctrl+G 实时切换）/ 关：不过滤，全字集检索生僻汉字
                </div>
              </div>
              <label className="toggle-switch" style={{ flexShrink: 0 }}>
                <input
                  type="checkbox"
                  checked={Boolean(toggles.charset_filter)}
                  onChange={(e) => updateToggles({ charset_filter: e.target.checked })}
                />
                <span className="slider"></span>
              </label>
            </div>
          )}

          {isWanxiang && (
            <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', flexWrap: 'wrap', gap: '12px', padding: '14px 16px', borderRadius: '10px', backgroundColor: 'var(--bg-tertiary)', border: '1px solid var(--border)', gridColumn: '1 / -1' }}>
              <div style={{ minWidth: 0 }}>
                <div style={{ fontSize: '14px', fontWeight: 700, color: 'var(--text-main)', marginBottom: '2px' }}>
                  上下文学习与预测 (user_predict)
                </div>
                <div style={{ fontSize: '12px', color: 'var(--text-dim)' }}>
                  控制万象上屏后的默认预测行为：关闭预测 / 上下文调频 / 弹出预测
                </div>
              </div>
              <div
                style={{
                  display: 'inline-flex',
                  padding: '3px',
                  borderRadius: '8px',
                  backgroundColor: 'var(--bg-primary)',
                  border: '1px solid var(--border)',
                  gap: '2px',
                  flexShrink: 0,
                }}
              >
                {[
                  { id: '', label: '方案默认' },
                  { id: 'off', label: '关闭预测' },
                  { id: 'reorder', label: '上下文调频' },
                  { id: 'post', label: '弹出预测' },
                ].map((opt) => {
                  const isActive = (toggles.user_predict_mode || '') === opt.id;
                  return (
                    <button
                      key={opt.id || 'default'}
                      type="button"
                      onClick={() => updateToggles({ user_predict_mode: opt.id })}
                      style={{
                        padding: '5px 11px',
                        borderRadius: '6px',
                        border: 'none',
                        fontSize: '12px',
                        fontWeight: isActive ? 700 : 500,
                        cursor: 'pointer',
                        backgroundColor: isActive ? 'rgba(56, 189, 248, 0.2)' : 'transparent',
                        color: isActive ? '#38bdf8' : 'var(--text-dim)',
                        whiteSpace: 'nowrap',
                        transition: 'all 0.15s ease',
                      }}
                    >
                      {opt.label}
                    </button>
                  );
                })}
              </div>
            </div>
          )}

          {isWanxiang && (
            <div style={{ display: 'flex', flexDirection: 'column', gap: '10px', padding: '14px 16px', borderRadius: '10px', backgroundColor: 'var(--bg-tertiary)', border: '1px solid var(--border)', gridColumn: '1 / -1' }}>
              <div>
                <div style={{ fontSize: '14px', fontWeight: 700, color: 'var(--text-main)', marginBottom: '2px' }}>
                  万象底层输入特性开关
                </div>
                <div style={{ fontSize: '12px', color: 'var(--text-dim)' }}>
                  精准控制万象默认开启的自动补全联想、斜杠 / 符号指令、混输加空格与快捷键拦截（保存部署后生效）
                </div>
              </div>
              <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(260px, 1fr))', gap: '8px' }}>
                {([
                  { key: 'wx_enable_completion', title: '中文拼音字母补全联想', desc: '关闭后不再根据未打完的拼音自动猜测后续音节' },
                  { key: 'wx_english_completion', title: '英文 / 混输前缀联想', desc: '关闭后打 em 不再弹出一长串英文补全候选' },
                  { key: 'wx_slash_symbols', title: '斜杠 / 符号表与特殊指令', desc: '关闭后按 / 直接上屏 /，不再触发 /ebq、/sym、/zrm' },
                  { key: 'wx_partial_commit', title: 'Ctrl + 1~0 局部上屏', desc: '关闭后避免与浏览器 / IDE 切标签快捷键冲突' },
                  { key: 'wx_auto_phrase', title: '无感自动造词', desc: '关闭后不再按段自动学词，保持词库纯净' },
                  { key: 'wx_url_email_recognizer', title: '网址 / 邮箱直通识别', desc: '关闭后输入 www. 或 @ 不进入特殊直通状态' },
                ] as const).map((item) => {
                  const checked = toggles[item.key] ?? true;
                  return (
                    <div
                      key={item.key}
                      style={{
                        display: 'flex',
                        alignItems: 'center',
                        justifyContent: 'space-between',
                        gap: '10px',
                        padding: '10px 12px',
                        borderRadius: '8px',
                        backgroundColor: 'var(--bg-primary)',
                        border: checked ? '1px solid var(--border)' : '1px solid rgba(56, 189, 248, 0.45)',
                      }}
                    >
                      <div style={{ minWidth: 0 }}>
                        <div style={{ fontSize: '12.5px', fontWeight: 600, color: 'var(--text-main)' }}>{item.title}</div>
                        <div style={{ fontSize: '11px', color: 'var(--text-dim)', marginTop: '2px' }}>{item.desc}</div>
                      </div>
                      <label className="toggle-switch" style={{ flexShrink: 0 }}>
                        <input
                          type="checkbox"
                          checked={checked}
                          onChange={(e) => updateToggles({ [item.key]: e.target.checked })}
                        />
                        <span className="slider"></span>
                      </label>
                    </div>
                  );
                })}
              </div>
              <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', flexWrap: 'wrap', gap: '10px', padding: '10px 12px', borderRadius: '8px', backgroundColor: 'var(--bg-primary)', border: '1px solid var(--border)' }}>
                <div>
                  <div style={{ fontSize: '12.5px', fontWeight: 600, color: 'var(--text-main)' }}>中英混输自动加空格 (english_spacing)</div>
                  <div style={{ fontSize: '11px', color: 'var(--text-dim)', marginTop: '2px' }}>控制连续输入英文单词时是否自动插入空格</div>
                </div>
                <div style={{ display: 'inline-flex', padding: '2px', borderRadius: '7px', backgroundColor: 'var(--bg-tertiary)', border: '1px solid var(--border)', gap: '2px' }}>
                  {[
                    { id: '', label: '智能默认' },
                    { id: 'off', label: '关闭' },
                    { id: 'before', label: '前加' },
                    { id: 'after', label: '后加' },
                  ].map((opt) => {
                    const active = (toggles.wx_english_spacing || '') === opt.id || (opt.id === '' && toggles.wx_english_spacing === 'smart');
                    return (
                      <button
                        key={opt.id || 'smart'}
                        type="button"
                        onClick={() => updateToggles({ wx_english_spacing: opt.id })}
                        style={{
                          padding: '4px 10px',
                          borderRadius: '5px',
                          border: 'none',
                          fontSize: '11.5px',
                          fontWeight: active ? 700 : 500,
                          cursor: 'pointer',
                          backgroundColor: active ? 'rgba(56, 189, 248, 0.2)' : 'transparent',
                          color: active ? '#38bdf8' : 'var(--text-dim)',
                        }}
                      >
                        {opt.label}
                      </button>
                    );
                  })}
                </div>
              </div>
            </div>
          )}

          {/* Octagram 上下文语言模型卡片 (雾凇全拼与双拼 / 万象 / 白霜 / 薄荷 / 本地检测到模型) */}
          {(isWanxiang || isIce || isFrost || isMint || availableGrammarModels.length > 0) && (
            <div
              style={{
                gridColumn: '1 / -1',
                marginTop: '4px',
                padding: '18px 20px',
                borderRadius: '12px',
                backgroundColor: toggles.enable_grammar ? 'rgba(2, 132, 199, 0.06)' : 'var(--bg-tertiary)',
                border: toggles.enable_grammar ? '1.5px solid #0284c7' : '1px solid var(--border)',
                transition: 'all 0.25s ease',
              }}
            >
              {/* 卡片顶部行 */}
              <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between' }}>
                <div style={{ display: 'flex', alignItems: 'center', gap: '12px' }}>
                  <div
                    style={{
                      width: '36px',
                      height: '36px',
                      borderRadius: '8px',
                      backgroundColor: toggles.enable_grammar ? '#0284c7' : 'rgba(148, 163, 184, 0.2)',
                      display: 'flex',
                      alignItems: 'center',
                      justifyContent: 'center',
                      color: toggles.enable_grammar ? '#ffffff' : 'var(--text-dim)',
                      flexShrink: 0,
                    }}
                  >
                    <Cpu size={20} />
                  </div>
                  <div>
                    <div style={{ display: 'flex', alignItems: 'center', gap: '10px' }}>
                      <span style={{ fontSize: '15px', fontWeight: 700, color: 'var(--text-main)' }}>
                        Octagram 上下文语言模型 (整句预测与智能加权)
                      </span>
                      {availableGrammarModels.length > 0 ? (
                        <span
                          style={{
                            fontSize: '11px',
                            padding: '2px 8px',
                            borderRadius: '10px',
                            backgroundColor: 'rgba(34, 197, 94, 0.15)',
                            color: '#22c55e',
                            fontWeight: 600,
                            display: 'inline-flex',
                            alignItems: 'center',
                            gap: '4px',
                          }}
                        >
                          <span style={{ width: '6px', height: '6px', borderRadius: '50%', backgroundColor: '#22c55e' }}></span>
                          已识别本地模型 ({availableGrammarModels.map((m) => m.filename).join(', ')})
                        </span>
                      ) : (
                        <span
                          style={{
                            fontSize: '11px',
                            padding: '2px 8px',
                            borderRadius: '10px',
                            backgroundColor: 'rgba(234, 179, 8, 0.15)',
                            color: '#eab308',
                            fontWeight: 600,
                          }}
                        >
                          未检测到 .gram 模型文件
                        </span>
                      )}
                    </div>
                    <div style={{ fontSize: '12px', color: 'var(--text-dim)', marginTop: '2px' }}>
                      通过 n-gram 统计语法模型对上下文进行多词搭配判定，大幅提升整句输入与生僻搭配首选命中率
                    </div>
                  </div>
                </div>

                <label className="toggle-switch">
                  <input
                    type="checkbox"
                    checked={Boolean(toggles.enable_grammar)}
                    onChange={(e) => {
                      const checked = e.target.checked;
                      let defaultModel = toggles.grammar_model;
                      if (checked && (!defaultModel || defaultModel.trim() === '')) {
                        defaultModel = availableGrammarModels[0]?.name || (isWanxiang ? 'wanxiang-lts-zh-hans' : 'zh-hans-t-essay-bgw');
                      }
                      const rec = getRecommendedGrammarLens(defaultModel || '', isWanxiang);
                      updateToggles({
                        enable_grammar: checked,
                        grammar_model: defaultModel,
                        grammar_collocation_max_length: rec.max,
                        grammar_collocation_min_length: rec.min,
                      });
                    }}
                  />
                  <span className="slider"></span>
                </label>
              </div>

              {/* 展开的语言模型参数配置 */}
              {toggles.enable_grammar && (() => {
                const activeModelName = toggles.grammar_model || availableGrammarModels[0]?.name || (isWanxiang ? 'wanxiang-lts-zh-hans' : 'zh-hans-t-essay-bgw');
                const recLens = getRecommendedGrammarLens(activeModelName, isWanxiang);
                const curMaxLen = toggles.grammar_collocation_max_length && toggles.grammar_collocation_max_length > 0 ? toggles.grammar_collocation_max_length : recLens.max;
                const curMinLen = toggles.grammar_collocation_min_length && toggles.grammar_collocation_min_length > 0 ? toggles.grammar_collocation_min_length : recLens.min;
                const isModifiedFromRec = curMaxLen !== recLens.max || curMinLen !== recLens.min;
                return (
                  <div
                    style={{
                      marginTop: '16px',
                      paddingTop: '16px',
                      borderTop: '1px solid var(--border)',
                      display: 'flex',
                      flexDirection: 'column',
                      gap: '14px',
                    }}
                  >
                    <div style={{ display: 'grid', gridTemplateColumns: '1.2fr 1fr 1fr', gap: '14px', alignItems: 'end' }}>
                      {/* 模型文件选择 */}
                      <div>
                        <label style={{ fontSize: '12px', fontWeight: 600, color: 'var(--text-main)', display: 'block', marginBottom: '6px' }}>
                          绑定的语法模型名称 (grammar/language)
                        </label>
                        {availableGrammarModels.length > 0 ? (
                          <select
                            value={toggles.grammar_model || availableGrammarModels[0]?.name || ''}
                            onChange={(e) => {
                              const val = e.target.value;
                              const rec = getRecommendedGrammarLens(val, isWanxiang);
                              updateToggles({
                                grammar_model: val,
                                grammar_collocation_max_length: rec.max,
                                grammar_collocation_min_length: rec.min,
                              });
                            }}
                            style={{
                              width: '100%',
                              padding: '8px 10px',
                              borderRadius: '8px',
                              backgroundColor: 'var(--bg-secondary)',
                              border: '1px solid var(--border)',
                              color: 'var(--text-main)',
                              fontSize: '13px',
                            }}
                          >
                            {availableGrammarModels.map((m) => (
                              <option key={m.name} value={m.name}>
                                {m.filename} ({m.size_formatted})
                              </option>
                            ))}
                          </select>
                        ) : (
                          <input
                            type="text"
                            value={toggles.grammar_model || (isWanxiang ? 'wanxiang-lts-zh-hans' : 'zh-hans-t-essay-bgw')}
                            onChange={(e) => {
                              const val = e.target.value;
                              const rec = getRecommendedGrammarLens(val, isWanxiang);
                              updateToggles({
                                grammar_model: val,
                                grammar_collocation_max_length: rec.max,
                                grammar_collocation_min_length: rec.min,
                              });
                            }}
                            placeholder="模型文件名（不含 .gram 后缀）"
                            style={{
                              width: '100%',
                              padding: '8px 10px',
                              borderRadius: '8px',
                              backgroundColor: 'var(--bg-secondary)',
                              border: '1px solid var(--border)',
                              color: 'var(--text-main)',
                              fontSize: '13px',
                            }}
                          />
                        )}
                      </div>

                      {/* 搭配最大长度 */}
                      <div>
                        <div style={{ display: 'flex', justifyContent: 'space-between', marginBottom: '6px' }}>
                          <label style={{ fontSize: '12px', fontWeight: 600, color: 'var(--text-main)' }}>
                            搭配最大长度 <span style={{ fontSize: '11px', color: '#10b981', fontWeight: 500 }}>(推荐 {recLens.max} 词)</span>
                          </label>
                          <span style={{ fontSize: '12px', fontWeight: 700, color: '#0284c7' }}>
                            {curMaxLen} 词
                          </span>
                        </div>
                        <input
                          type="range"
                          min="2"
                          max="8"
                          step="1"
                          value={curMaxLen}
                          onChange={(e) => updateToggles({ grammar_collocation_max_length: parseInt(e.target.value, 10) })}
                          style={{ width: '100%', cursor: 'pointer' }}
                          title="万象模型推荐 6 词，Qwen 等轻量模型推荐 5 词；过大数值可能引起长句输入卡顿"
                        />
                      </div>

                      {/* 搭配最小长度 */}
                      <div>
                        <div style={{ display: 'flex', justifyContent: 'space-between', marginBottom: '6px' }}>
                          <label style={{ fontSize: '12px', fontWeight: 600, color: 'var(--text-main)' }}>
                            搭配最小长度 <span style={{ fontSize: '11px', color: '#10b981', fontWeight: 500 }}>(推荐 {recLens.min} 词)</span>
                          </label>
                          <span style={{ fontSize: '12px', fontWeight: 700, color: '#0284c7' }}>
                            {curMinLen} 词
                          </span>
                        </div>
                        <input
                          type="range"
                          min="1"
                          max="4"
                          step="1"
                          value={curMinLen}
                          onChange={(e) => updateToggles({ grammar_collocation_min_length: parseInt(e.target.value, 10) })}
                          style={{ width: '100%', cursor: 'pointer' }}
                          title={isWanxiang ? "万象拼音官方默认推荐 2 词（覆盖二字词与长句上下文预测）" : "雾凇/白霜搭配万象模型推荐 3 词，Qwen 模型推荐 2 词"}
                        />
                      </div>
                    </div>

                  {/* 贴心说明与提示 */}
                  <div
                    style={{
                      display: 'flex',
                      alignItems: 'center',
                      justifyContent: 'space-between',
                      padding: '10px 14px',
                      borderRadius: '8px',
                      backgroundColor: 'var(--bg-secondary)',
                      fontSize: '12px',
                      color: 'var(--text-dim)',
                      gap: '10px',
                      flexWrap: 'wrap',
                    }}
                  >
                    <span>
                      💡 切换模型时会自动将最大/最小搭配长度设为推荐值（当前推荐：<strong>{recLens.max} / {recLens.min}</strong>）。修改后请点击右上角【保存并部署】。
                    </span>
                    <div style={{ display: 'flex', alignItems: 'center', gap: '8px', flexShrink: 0 }}>
                      {isModifiedFromRec && (
                        <button
                          type="button"
                          onClick={() => updateToggles({
                            grammar_collocation_max_length: recLens.max,
                            grammar_collocation_min_length: recLens.min,
                          })}
                          style={{
                            padding: '4px 10px',
                            borderRadius: '6px',
                            backgroundColor: 'rgba(16, 185, 129, 0.14)',
                            border: '1px solid rgba(16, 185, 129, 0.4)',
                            color: '#10b981',
                            fontSize: '11px',
                            fontWeight: 600,
                            cursor: 'pointer',
                          }}
                        >
                          恢复推荐值 ({recLens.max}/{recLens.min})
                        </button>
                      )}
                      {userDir && (
                        <button
                          type="button"
                          onClick={() => invoke('open_in_explorer', { path: userDir })}
                          style={{
                            display: 'inline-flex',
                            alignItems: 'center',
                            gap: '4px',
                            padding: '4px 10px',
                            borderRadius: '6px',
                            backgroundColor: 'var(--bg-tertiary)',
                            border: '1px solid var(--border)',
                            color: 'var(--text-main)',
                            fontSize: '11px',
                            cursor: 'pointer',
                          }}
                        >
                          <FolderOpen size={13} /> 打开配置目录
                        </button>
                      )}
                    </div>
                  </div>
                </div>
              );
            })()}
            </div>
          )}
        </div>
      </div>

      <CandidateSortingCard
        toggles={toggles}
        isIce={isIce}
        isIceDoublePinyin={isIceDoublePinyin}
        updateToggles={updateToggles}
      />

      {onCustomLuaScriptsChange && (
        <CustomLuaCard
          userDir={userDir}
          scripts={customLuaScripts}
          onChange={onCustomLuaScriptsChange}
          onRefresh={onRefresh}
        />
      )}

      {onShiEmojiChange && (
        <ShiEmojiCard
          installed={shiEmojiInstalled}
          switcherHotkeys={switcherHotkeys}
          config={
            shiEmoji || {
              enabled: false,
              default_state: 'remember',
              tier: 'general',
              zero_key: false,
              emoji_only: false,
              skin: 'default',
              gender: 'neutral',
              adult: true,
            }
          }
          onChange={onShiEmojiChange}
          onNavigateToStore={onNavigateToStore}
        />
      )}
        </>
      )}

      {/* 新建词库文件模态弹窗 */}
      {showSchemaDicts && newDictModalOpen && (
        <div
          style={{
            position: 'fixed',
            top: 0,
            left: 0,
            right: 0,
            bottom: 0,
            backgroundColor: 'rgba(0, 0, 0, 0.65)',
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'center',
            zIndex: 9999,
            backdropFilter: 'blur(4px)',
          }}
          onClick={() => !creating && setNewDictModalOpen(false)}
        >
          <div
            style={{
              width: '460px',
              maxWidth: '90vw',
              backgroundColor: 'var(--bg-secondary)',
              border: '1px solid var(--border)',
              borderRadius: '16px',
              padding: '24px',
              boxShadow: '0 20px 40px rgba(0,0,0,0.5)',
            }}
            onClick={(e) => e.stopPropagation()}
          >
            <div style={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', marginBottom: '16px' }}>
              <div style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
                <Plus size={20} color="#38bdf8" />
                <span style={{ fontSize: '16px', fontWeight: 700, color: 'var(--text-main)' }}>新建自定义词库</span>
              </div>
              <button
                type="button"
                onClick={() => !creating && setNewDictModalOpen(false)}
                style={{ background: 'none', border: 'none', color: 'var(--text-muted)', cursor: 'pointer' }}
              >
                <X size={18} />
              </button>
            </div>

            <p style={{ fontSize: '13px', color: 'var(--text-muted)', marginBottom: '16px', lineHeight: 1.5 }}>
              输入词库标识名称（英文字母、数字或下划线，例如 <span className="mono" style={{ color: '#38bdf8' }}>medical</span> 或 <span className="mono" style={{ color: '#38bdf8' }}>game_terms</span>）。创建后将生成带有标准 Rime 词典头部的 YAML 模版，并自动挂载。
            </p>

            <div style={{ marginBottom: '16px' }}>
              <label style={{ display: 'block', fontSize: '12px', fontWeight: 600, color: 'var(--text-main)', marginBottom: '6px' }}>
                词库名称：
              </label>
              <div style={{ display: 'flex', alignItems: 'center', gap: '6px' }}>
                <input
                  type="text"
                  placeholder="如: medical, game_terms, my_words"
                  value={newDictName}
                  onChange={(e) => setNewDictName(e.target.value)}
                  onKeyDown={(e) => {
                    if (e.key === 'Enter') handleCreateEmptyDict();
                  }}
                  autoFocus
                  style={{
                    flex: 1,
                    padding: '9px 12px',
                    borderRadius: '8px',
                    backgroundColor: 'var(--bg-tertiary)',
                    border: '1px solid var(--border)',
                    color: 'var(--text-main)',
                    fontSize: '13px',
                    outline: 'none',
                  }}
                />
                <span className="mono" style={{ fontSize: '12px', color: 'var(--text-dim)' }}>.dict.yaml</span>
              </div>
              {newDictName.trim() && (
                <div className="mono" style={{ fontSize: '11px', color: '#34d399', marginTop: '6px' }}>
                  生成路径: custom_dicts/{newDictName.trim().replace(/[\s\-\.]/g, '_')}.dict.yaml
                </div>
              )}
            </div>

            <div style={{ display: 'flex', justifyContent: 'flex-end', gap: '10px' }}>
              <button
                type="button"
                onClick={() => setNewDictModalOpen(false)}
                disabled={creating}
                style={{
                  padding: '8px 16px',
                  borderRadius: '8px',
                  backgroundColor: 'var(--bg-tertiary)',
                  border: '1px solid var(--border)',
                  color: 'var(--text-main)',
                  fontSize: '13px',
                  cursor: creating ? 'not-allowed' : 'pointer',
                }}
              >
                取消
              </button>
              <button
                type="button"
                onClick={handleCreateEmptyDict}
                disabled={creating || !newDictName.trim()}
                className="btn-primary"
                style={{
                  padding: '8px 18px',
                  borderRadius: '8px',
                  fontSize: '13px',
                  fontWeight: 600,
                  cursor: (creating || !newDictName.trim()) ? 'not-allowed' : 'pointer',
                }}
              >
                {creating ? '创建中...' : '确认创建并打开编辑'}
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
};
