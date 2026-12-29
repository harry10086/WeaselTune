import React, { useEffect, useMemo, useState } from 'react';
import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import {
  AlertCircle,
  BookMarked,
  CheckCircle2,
  Cpu,
  Download,
  ExternalLink,
  FolderOpen,
  Globe,
  Package,
  Puzzle,
  RefreshCw,
  ShieldCheck,
  Sparkles,
  Trash2,
} from 'lucide-react';
import {
  SchemaInstallProgress,
  SchemaInstallResult,
  SchemaStoreItem,
  SchemaUninstallResult,
  SchemaVariantSpec,
} from '../types';

interface SchemaStoreViewProps {
  userDir?: string;
  showToast: (text: string, type?: 'success' | 'error') => void;
  onInstalledOrUpdated?: () => Promise<void> | void;
}

const MIRROR_PRESETS = [
  { id: 'direct', label: '直连 GitHub', prefix: '' },
  { id: 'ghfast', label: 'ghfast.top 加速', prefix: 'https://ghfast.top/' },
  { id: 'ghproxy', label: 'gh-proxy.com 加速', prefix: 'https://gh-proxy.com/' },
  { id: 'custom', label: '自定义镜像', prefix: '' },
] as const;

const WANXIANG_GROUP_INFO: Record<string, { title: string; badge: string; summary: string }> = {
  Base: {
    title: '标准版 (Base)',
    badge: '推荐通用',
    summary: '带声调完整词库与全套 Lua 增强（超级提示、手动调序、上下文调频等），适合纯全拼与纯双拼用户。',
  },
  Lite: {
    title: '轻量版 (Lite / T9)',
    badge: '含九键',
    summary: '无声调词库并精简部分 Lua 模块，与 T9 九键方案打包发布，占用更低、响应更快。',
  },
  Pure: {
    title: '精简版 (Pure)',
    badge: '免 Lua',
    summary: '追求最小词库体积、仅需基础拼音输入功能，适合 Win7 / 低版本或不支持 Lua 插件的环境。',
  },
  Pro: {
    title: '增强版 (Pro · 辅助码)',
    badge: '双拼+辅助码',
    summary: '独立完整配置包（含词库，支持任意双拼挂载），下载包即对应所选辅助码方案，适合双拼 + 辅助码进阶用户。',
  },
};

function formatBytes(bytes?: number | null): string {
  if (!bytes || bytes <= 0) return '';
  if (bytes >= 1024 * 1024) {
    return `${(bytes / (1024 * 1024)).toFixed(1)} MB`;
  }
  return `${Math.round(bytes / 1024)} KB`;
}

function formatDate(iso?: string | null): string {
  if (!iso) return '';
  if (iso.length >= 10) return iso.slice(0, 10);
  return iso;
}

export const SchemaStoreView: React.FC<SchemaStoreViewProps> = ({
  userDir,
  showToast,
  onInstalledOrUpdated,
}) => {
  const [items, setItems] = useState<SchemaStoreItem[]>([]);
  const [loading, setLoading] = useState(true);
  const [checkingUpdates, setCheckingUpdates] = useState(false);
  const [checkingItemId, setCheckingItemId] = useState<string | null>(null);
  const [lastCheckedAt, setLastCheckedAt] = useState<string | null>(null);
  const [installingId, setInstallingId] = useState<string | null>(null);
  const [uninstallingId, setUninstallingId] = useState<string | null>(null);
  const [confirmUninstallId, setConfirmUninstallId] = useState<string | null>(null);
  const [progressMap, setProgressMap] = useState<Record<string, SchemaInstallProgress>>({});

  // Selected variant per item (wanxiang: base/lite/pure/pro-*; qwen14b_dicts: cs_ai/...; frost_cell_dicts: idiom/...)
  const [selectedVariants, setSelectedVariants] = useState<Record<string, string>>({
    wanxiang: 'base',
    qwen14b_dicts: 'cs_ai',
    frost_cell_dicts: 'idiom',
  });

  // Mirror settings persisted in localStorage
  const [mirrorPreset, setMirrorPreset] = useState<string>(
    () => localStorage.getItem('weaseltune_mirror_preset') || 'direct'
  );
  const [customMirror, setCustomMirror] = useState<string>(
    () => localStorage.getItem('weaseltune_custom_mirror') || ''
  );
  const [autoDeploy, setAutoDeploy] = useState<boolean>(
    () => localStorage.getItem('weaseltune_store_auto_deploy') !== 'false'
  );
  const [cleanOthers, setCleanOthers] = useState<boolean>(
    () => localStorage.getItem('weaseltune_store_clean_others') !== 'false'
  );

  const effectiveMirrorPrefix = useMemo(() => {
    if (mirrorPreset === 'custom') return customMirror.trim();
    const found = MIRROR_PRESETS.find((m) => m.id === mirrorPreset);
    return found ? found.prefix : '';
  }, [mirrorPreset, customMirror]);

  useEffect(() => {
    localStorage.setItem('weaseltune_mirror_preset', mirrorPreset);
  }, [mirrorPreset]);

  useEffect(() => {
    localStorage.setItem('weaseltune_custom_mirror', customMirror);
  }, [customMirror]);

  useEffect(() => {
    localStorage.setItem('weaseltune_store_auto_deploy', String(autoDeploy));
  }, [autoDeploy]);

  useEffect(() => {
    localStorage.setItem('weaseltune_store_clean_others', String(cleanOthers));
  }, [cleanOthers]);

  const loadCatalog = async () => {
    setLoading(true);
    try {
      const list = await invoke<SchemaStoreItem[]>('get_schema_store_catalog', {
        userDir: userDir || '',
      });
      setItems(list);
      // Sync wanxiang selected variant with installed variant if present
      const wx = list.find((i) => i.id === 'wanxiang');
      if (wx?.installed_variant) {
        setSelectedVariants((prev) => ({ ...prev, wanxiang: wx.installed_variant! }));
      }
    } catch (err: any) {
      showToast(`读取方案列表失败: ${err?.toString() || err}`, 'error');
    } finally {
      setLoading(false);
    }
  };

  useEffect(() => {
    loadCatalog();
  }, [userDir]);

  // Listen for streaming download/extract progress events
  useEffect(() => {
    let unlisten: (() => void) | undefined;
    listen<SchemaInstallProgress>('schema-install-progress', (event) => {
      const p = event.payload;
      setProgressMap((prev) => ({ ...prev, [p.item_id]: p }));
    })
      .then((fn) => {
        unlisten = fn;
      })
      .catch(() => {});

    return () => {
      if (unlisten) unlisten();
    };
  }, []);

  const openExternalUrl = async (url: string) => {
    try {
      const { openUrl } = await import('@tauri-apps/plugin-opener');
      await openUrl(url);
    } catch {
      window.open(url, '_blank');
    }
  };

  const handleCheckUpdates = async () => {
    setCheckingUpdates(true);
    try {
      const updated = await invoke<SchemaStoreItem[]>('check_schema_store_updates', {
        userDir: userDir || '',
        selectedVariants,
        onlyItemId: null,
      });
      setItems(updated);
      const now = new Date();
      setLastCheckedAt(
        `${String(now.getHours()).padStart(2, '0')}:${String(now.getMinutes()).padStart(2, '0')}:${String(
          now.getSeconds()
        ).padStart(2, '0')}`
      );
      const updateCount = updated.filter((i) => i.has_update).length;
      const errCount = updated.filter((i) => i.check_error).length;
      if (updateCount > 0) {
        showToast(`检查完成：发现 ${updateCount} 个方案/模型有新版本可更新！`, 'success');
      } else if (errCount === updated.length) {
        showToast('检查更新失败，请检查网络连接或稍后再试', 'error');
      } else {
        showToast('检查完成：所有已记录版本的方案均已是最新', 'success');
      }
    } catch (err: any) {
      showToast(`检查更新失败: ${err?.toString() || err}`, 'error');
    } finally {
      setCheckingUpdates(false);
    }
  };

  const handleCheckSingleItemUpdate = async (item: SchemaStoreItem) => {
    if (checkingUpdates || checkingItemId || installingId || uninstallingId) return;
    setCheckingItemId(item.id);
    try {
      const updated = await invoke<SchemaStoreItem[]>('check_schema_store_updates', {
        userDir: userDir || '',
        selectedVariants,
        onlyItemId: item.id,
      });
      setItems((prev) =>
        updated.map((fresh) => {
          if (fresh.id === item.id) return fresh;
          const old = prev.find((o) => o.id === fresh.id);
          return old
            ? {
                ...fresh,
                latest_version: old.latest_version,
                latest_updated_at: old.latest_updated_at,
                latest_notes: old.latest_notes,
                asset_size_bytes: old.asset_size_bytes,
                has_update: old.has_update,
                check_error: old.check_error,
              }
            : fresh;
        })
      );
      const now = new Date();
      setLastCheckedAt(
        `${String(now.getHours()).padStart(2, '0')}:${String(now.getMinutes()).padStart(2, '0')}:${String(
          now.getSeconds()
        ).padStart(2, '0')}`
      );
      const found = updated.find((i) => i.id === item.id);
      if (!found) return;
      if (found.check_error) {
        showToast(`检查更新失败: ${found.check_error}`, 'error');
        return;
      }
      const curVar = selectedVariants[item.id] || item.default_variant;
      const isDict = item.kind === 'dict';
      const installedVer = isDict
        ? found.installed_variant_versions?.[curVar]
        : found.installed_version;
      const hasUpd = isDict
        ? Boolean(found.latest_version && installedVer && installedVer !== found.latest_version) ||
          (Boolean(found.latest_version) && !installedVer && (found.installed_variants || []).includes(curVar))
        : found.has_update;

      if (hasUpd) {
        showToast(
          `发现新版本 (${found.latest_version})！点击「立即更新」即可下载变更文件`,
          'success'
        );
      } else {
        showToast(
          `当前已是最新版本 (${found.latest_version || installedVer || '最新'})，无需重复下载`,
          'success'
        );
      }
    } catch (err: any) {
      showToast(`检查更新失败: ${err?.toString() || err}`, 'error');
    } finally {
      setCheckingItemId(null);
    }
  };

  const handleInstallOrUpdate = async (item: SchemaStoreItem) => {
    if (installingId) return;
    const chosenVariant =
      item.variants.length > 0
        ? selectedVariants[item.id] || item.installed_variant || item.default_variant
        : item.default_variant;

    setInstallingId(item.id);
    setProgressMap((prev) => ({
      ...prev,
      [item.id]: {
        item_id: item.id,
        stage: 'backing_up',
        downloaded_bytes: 0,
        total_bytes: item.asset_size_bytes || null,
        percent: 0,
        message: '准备下载安装...',
      },
    }));

    try {
      const res = await invoke<SchemaInstallResult>('install_or_update_schema', {
        userDir: userDir || '',
        itemId: item.id,
        variantId: chosenVariant,
        mirrorPrefix: effectiveMirrorPrefix || null,
        autoDeploy: item.kind === 'schema' ? autoDeploy : false,
        cleanOthers: item.kind === 'schema' ? cleanOthers : false,
      });

      showToast(res.message, 'success');
      // Refresh local catalog state + refresh App config so newly installed schemas appear immediately
      const refreshed = await invoke<SchemaStoreItem[]>('get_schema_store_catalog', {
        userDir: userDir || '',
      });
      setItems((prev) =>
        refreshed.map((fresh) => {
          const old = prev.find((o) => o.id === fresh.id);
          return {
            ...fresh,
            latest_version: old?.latest_version ?? fresh.latest_version,
            latest_updated_at: old?.latest_updated_at ?? fresh.latest_updated_at,
            latest_notes: old?.latest_notes ?? fresh.latest_notes,
            asset_size_bytes: old?.asset_size_bytes ?? fresh.asset_size_bytes,
            has_update: fresh.id === item.id ? false : (old?.has_update ?? false),
          };
        })
      );
      if (onInstalledOrUpdated) {
        await onInstalledOrUpdated();
      }
    } catch (err: any) {
      const msg = err?.toString() || String(err);
      setProgressMap((prev) => ({
        ...prev,
        [item.id]: {
          item_id: item.id,
          stage: 'error',
          downloaded_bytes: 0,
          total_bytes: null,
          percent: null,
          message: msg,
        },
      }));
      showToast(`安装失败: ${msg}`, 'error');
    } finally {
      setInstallingId(null);
    }
  };

  const handleUninstall = async (item: SchemaStoreItem) => {
    if (installingId || uninstallingId) return;
    setUninstallingId(item.id);
    setConfirmUninstallId(null);
    try {
      const res = await invoke<SchemaUninstallResult>('uninstall_schema_store_item', {
        userDir: userDir || '',
        itemId: item.id,
        autoDeploy: item.kind === 'grammar' ? false : autoDeploy,
      });
      showToast(res.message, 'success');
      const refreshed = await invoke<SchemaStoreItem[]>('get_schema_store_catalog', {
        userDir: userDir || '',
      });
      setItems((prev) =>
        refreshed.map((fresh) => {
          const old = prev.find((o) => o.id === fresh.id);
          return {
            ...fresh,
            latest_version: old?.latest_version ?? fresh.latest_version,
            latest_updated_at: old?.latest_updated_at ?? fresh.latest_updated_at,
            latest_notes: old?.latest_notes ?? fresh.latest_notes,
            asset_size_bytes: old?.asset_size_bytes ?? fresh.asset_size_bytes,
            has_update: false,
          };
        })
      );
      if (onInstalledOrUpdated) {
        await onInstalledOrUpdated();
      }
    } catch (err: any) {
      showToast(`卸载失败: ${err?.toString() || err}`, 'error');
    } finally {
      setUninstallingId(null);
    }
  };

  const updateAvailableCount = useMemo(
    () => items.filter((i) => i.has_update).length,
    [items]
  );

  const schemaItems = useMemo(() => items.filter((i) => i.kind === 'schema'), [items]);
  const grammarItems = useMemo(() => items.filter((i) => i.kind === 'grammar'), [items]);
  const dictItems = useMemo(() => items.filter((i) => i.kind === 'dict'), [items]);
  const pluginItems = useMemo(() => items.filter((i) => i.kind === 'plugin'), [items]);

  const renderStatusBadge = (item: SchemaStoreItem) => {
    if (item.has_update) {
      return (
        <span
          style={{
            fontSize: '11px',
            fontWeight: 700,
            padding: '3px 9px',
            borderRadius: '10px',
            backgroundColor: 'rgba(251, 191, 36, 0.16)',
            color: 'var(--accent-amber)',
            border: '1px solid rgba(251, 191, 36, 0.35)',
            whiteSpace: 'nowrap',
          }}
        >
          发现新版本
        </span>
      );
    }
    if (item.installed && item.installed_version) {
      return (
        <span
          style={{
            fontSize: '11px',
            fontWeight: 700,
            padding: '3px 9px',
            borderRadius: '10px',
            backgroundColor: 'rgba(52, 211, 153, 0.15)',
            color: 'var(--accent-green)',
            border: '1px solid rgba(52, 211, 153, 0.3)',
            whiteSpace: 'nowrap',
          }}
        >
          已安装 {item.installed_version}
        </span>
      );
    }
    if (item.detected_locally) {
      return (
        <span
          style={{
            fontSize: '11px',
            fontWeight: 700,
            padding: '3px 9px',
            borderRadius: '10px',
            backgroundColor: 'var(--accent-glow)',
            color: 'var(--accent)',
            border: '1px solid var(--border-accent)',
            whiteSpace: 'nowrap',
          }}
        >
          本地已存在
        </span>
      );
    }
    return (
      <span
        style={{
          fontSize: '11px',
          fontWeight: 600,
          padding: '3px 9px',
          borderRadius: '10px',
          backgroundColor: 'var(--bg-elevated)',
          color: 'var(--text-dim)',
          border: '1px solid var(--border)',
          whiteSpace: 'nowrap',
        }}
      >
        未安装
      </span>
    );
  };

  const renderWanxiangVariantPicker = (item: SchemaStoreItem) => {
    const curVariantId = selectedVariants[item.id] || item.installed_variant || 'base';
    const curVariant: SchemaVariantSpec | undefined =
      item.variants.find((v) => v.id === curVariantId) || item.variants[0];
    const curGroup = curVariant?.group || 'Base';
    const proVariants = item.variants.filter((v) => v.group === 'Pro');
    const groupInfo = WANXIANG_GROUP_INFO[curGroup];

    const selectGroup = (group: string) => {
      if (group === 'Pro') {
        const nextPro = curGroup === 'Pro' ? curVariantId : 'pro-zrm';
        setSelectedVariants((prev) => ({ ...prev, [item.id]: nextPro }));
      } else {
        const match = item.variants.find((v) => v.group === group);
        if (match) {
          setSelectedVariants((prev) => ({ ...prev, [item.id]: match.id }));
        }
      }
    };

    return (
      <div
        style={{
          padding: '14px 16px',
          borderRadius: '10px',
          backgroundColor: 'var(--bg-tertiary)',
          border: '1px solid var(--border)',
          display: 'flex',
          flexDirection: 'column',
          gap: '10px',
        }}
      >
        <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', flexWrap: 'wrap', gap: '8px' }}>
          <span style={{ fontSize: '12px', fontWeight: 700, color: 'var(--text-main)' }}>
            选择万象版本（Base / Lite / Pure / Pro）
          </span>
          {curVariant && (
            <span className="mono" style={{ fontSize: '11px', color: 'var(--text-dim)' }}>
              安装包: {curVariant.asset_name}
            </span>
          )}
        </div>

        {/* 4 大版本选择 */}
        <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(150px, 1fr))', gap: '8px' }}>
          {(['Base', 'Lite', 'Pure', 'Pro'] as const).map((grp) => {
            const active = curGroup === grp;
            const info = WANXIANG_GROUP_INFO[grp];
            return (
              <button
                key={grp}
                type="button"
                onClick={() => selectGroup(grp)}
                style={{
                  padding: '9px 12px',
                  borderRadius: '8px',
                  border: active ? '1px solid var(--border-accent)' : '1px solid var(--border)',
                  backgroundColor: active ? 'var(--accent-glow)' : 'var(--bg-card)',
                  color: active ? 'var(--accent)' : 'var(--text-primary)',
                  cursor: 'pointer',
                  textAlign: 'left',
                  display: 'flex',
                  flexDirection: 'column',
                  gap: '3px',
                }}
              >
                <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', gap: '6px' }}>
                  <span style={{ fontSize: '13px', fontWeight: 700 }}>{grp}</span>
                  <span
                    style={{
                      fontSize: '10px',
                      padding: '1px 6px',
                      borderRadius: '4px',
                      backgroundColor: active ? 'rgba(56, 189, 248, 0.2)' : 'var(--bg-elevated)',
                      color: active ? 'var(--accent)' : 'var(--text-dim)',
                    }}
                  >
                    {info.badge}
                  </span>
                </div>
                <span style={{ fontSize: '11px', color: 'var(--text-dim)' }}>
                  {info.title.replace(/\s*\(.+\)/, '')}
                </span>
              </button>
            );
          })}
        </div>

        {/* 当前所选大版本的详细说明 */}
        {groupInfo && (
          <div
            style={{
              fontSize: '12px',
              color: 'var(--text-muted)',
              lineHeight: 1.55,
              padding: '8px 10px',
              borderRadius: '8px',
              backgroundColor: 'var(--bg-card)',
              border: '1px solid var(--border-light)',
            }}
          >
            <strong style={{ color: 'var(--text-main)' }}>{groupInfo.title}：</strong>
            {groupInfo.summary}
          </div>
        )}

        {/* Pro 辅助码二级选择器 */}
        {curGroup === 'Pro' && (
          <div style={{ display: 'flex', flexDirection: 'column', gap: '6px' }}>
            <div style={{ fontSize: '12px', fontWeight: 600, color: 'var(--text-main)' }}>
              选择 Pro 辅助码类型（独立完整包，支持任意双拼挂载）：
            </div>
            <div style={{ display: 'flex', flexWrap: 'wrap', gap: '6px' }}>
              {proVariants.map((pv) => {
                const active = curVariantId === pv.id;
                return (
                  <button
                    key={pv.id}
                    type="button"
                    onClick={() => setSelectedVariants((prev) => ({ ...prev, [item.id]: pv.id }))}
                    style={{
                      padding: '5px 10px',
                      borderRadius: '6px',
                      border: active ? '1px solid var(--border-accent)' : '1px solid var(--border)',
                      backgroundColor: active ? 'var(--accent-glow)' : 'var(--bg-card)',
                      color: active ? 'var(--accent)' : 'var(--text-muted)',
                      fontSize: '12px',
                      fontWeight: active ? 700 : 500,
                      cursor: 'pointer',
                    }}
                  >
                    {pv.label.replace('Pro · ', '')}
                  </button>
                );
              })}
            </div>
          </div>
        )}
      </div>
    );
  };

  const renderDictVariantPicker = (item: SchemaStoreItem) => {
    const curVariantId = selectedVariants[item.id] || item.default_variant || 'cs_ai';
    const curVariant = item.variants.find((v) => v.id === curVariantId) || item.variants[0];
    const installedSet = new Set(item.installed_variants || []);

    return (
      <div
        style={{
          padding: '14px 16px',
          borderRadius: '10px',
          backgroundColor: 'var(--bg-tertiary)',
          border: '1px solid var(--border)',
          display: 'flex',
          flexDirection: 'column',
          gap: '10px',
        }}
      >
        <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', flexWrap: 'wrap', gap: '8px' }}>
          <span style={{ fontSize: '12px', fontWeight: 700, color: 'var(--text-main)' }}>
            选择要下载的校准词库（支持按需逐个安装多个，已下载 {installedSet.size} / {item.variants.length}）
          </span>
          {curVariant && (
            <span className="mono" style={{ fontSize: '11px', color: 'var(--text-dim)' }}>
              保存至: custom_dicts/{curVariant.id}.dict.yaml
            </span>
          )}
        </div>

        <div style={{ display: 'grid', gridTemplateColumns: 'repeat(auto-fit, minmax(210px, 1fr))', gap: '8px' }}>
          {item.variants.map((v) => {
            const active = curVariantId === v.id;
            const isDownloaded = installedSet.has(v.id);
            return (
              <button
                key={v.id}
                type="button"
                onClick={() => setSelectedVariants((prev) => ({ ...prev, [item.id]: v.id }))}
                style={{
                  padding: '9px 12px',
                  borderRadius: '8px',
                  border: active ? '1px solid var(--border-accent)' : '1px solid var(--border)',
                  backgroundColor: active ? 'var(--accent-glow)' : 'var(--bg-card)',
                  color: active ? 'var(--accent)' : 'var(--text-primary)',
                  cursor: 'pointer',
                  textAlign: 'left',
                  display: 'flex',
                  alignItems: 'center',
                  justifyContent: 'space-between',
                  gap: '8px',
                }}
              >
                <span style={{ fontSize: '12.5px', fontWeight: active ? 700 : 600 }}>
                  {v.label}
                </span>
                {isDownloaded && (
                  <span
                    style={{
                      fontSize: '10px',
                      fontWeight: 700,
                      padding: '1px 6px',
                      borderRadius: '4px',
                      backgroundColor: 'rgba(52, 211, 153, 0.16)',
                      color: 'var(--accent-green)',
                      flexShrink: 0,
                    }}
                  >
                    已下载
                  </span>
                )}
              </button>
            );
          })}
        </div>

        {curVariant && (
          <div
            style={{
              fontSize: '12px',
              color: 'var(--text-muted)',
              lineHeight: 1.55,
              padding: '8px 10px',
              borderRadius: '8px',
              backgroundColor: 'var(--bg-card)',
              border: '1px solid var(--border-light)',
            }}
          >
            <strong style={{ color: 'var(--text-main)' }}>{curVariant.label}：</strong>
            {curVariant.description}
          </div>
        )}
      </div>
    );
  };

  const renderCard = (item: SchemaStoreItem) => {
    const isBusy = installingId === item.id;
    const isCheckingThis = checkingItemId === item.id;
    const progress = progressMap[item.id];
    const isWanxiang = item.id === 'wanxiang';
    const isGrammar = item.kind === 'grammar';
    const isDict = item.kind === 'dict';
    const isPlugin = item.kind === 'plugin';
    const curVariantId = selectedVariants[item.id] || item.default_variant;
    const selectedDictInstalled =
      isDict && (item.installed_variants || []).includes(curVariantId);
    const selectedDictInstalledVer = isDict
      ? item.installed_variant_versions?.[curVariantId]
      : item.installed_version;
    const isSelectedInstalled = isDict ? selectedDictInstalled : item.installed;
    const itemHasUpdate = isDict
      ? selectedDictInstalled &&
        Boolean(item.latest_version) &&
        selectedDictInstalledVer !== item.latest_version
      : item.has_update;

    let actionLabel = !isSelectedInstalled
      ? isDict
        ? '下载所选词库'
        : '一键下载安装'
      : itemHasUpdate
        ? isDict
          ? '立即更新词库'
          : '立即更新'
        : '检查更新';
    if (isCheckingThis) {
      actionLabel = '正在检查...';
    } else if (isBusy) {
      actionLabel =
        progress?.stage === 'extracting'
          ? '正在解压...'
          : progress?.stage === 'deploying'
            ? '正在部署...'
            : '正在下载...';
    }

    const isUntrackedLocal = !isDict && item.detected_locally && !item.installed_version;
    const shouldCheckFirst = isSelectedInstalled && !itemHasUpdate;

    return (
      <div
        key={item.id}
        className="glass-panel"
        style={{
          padding: '20px 22px',
          borderRadius: '14px',
          display: 'flex',
          flexDirection: 'column',
          gap: '14px',
          gridColumn: isWanxiang || isDict ? '1 / -1' : undefined,
          border: item.has_update ? '1px solid rgba(251, 191, 36, 0.45)' : '1px solid var(--border)',
        }}
      >
        {/* 顶部标题与状态 */}
        <div style={{ display: 'flex', alignItems: 'flex-start', justifyContent: 'space-between', gap: '12px' }}>
          <div style={{ display: 'flex', alignItems: 'flex-start', gap: '12px', minWidth: 0 }}>
            <div
              style={{
                width: '40px',
                height: '40px',
                borderRadius: '10px',
                backgroundColor: isGrammar
                  ? 'rgba(192, 132, 252, 0.14)'
                  : isDict
                    ? 'rgba(52, 211, 153, 0.14)'
                    : isPlugin
                      ? 'rgba(251, 191, 36, 0.14)'
                      : 'var(--accent-glow)',
                color: isGrammar
                  ? 'var(--accent-purple)'
                  : isDict
                    ? 'var(--accent-green)'
                    : isPlugin
                      ? 'var(--accent-amber)'
                      : 'var(--accent)',
                display: 'flex',
                alignItems: 'center',
                justifyContent: 'center',
                flexShrink: 0,
              }}
            >
              {isGrammar ? <Cpu size={20} /> : isDict ? <BookMarked size={20} /> : isPlugin ? <Puzzle size={20} /> : <Package size={20} />}
            </div>
            <div style={{ minWidth: 0 }}>
              <div style={{ display: 'flex', alignItems: 'center', gap: '8px', flexWrap: 'wrap' }}>
                <span style={{ fontSize: '15px', fontWeight: 700, color: 'var(--text-main)' }}>
                  {item.name}
                </span>
                {renderStatusBadge(item)}
              </div>
              <div style={{ display: 'flex', alignItems: 'center', gap: '8px', marginTop: '4px', flexWrap: 'wrap' }}>
                <button
                  type="button"
                  onClick={() => openExternalUrl(item.repo_url)}
                  style={{
                    display: 'inline-flex',
                    alignItems: 'center',
                    gap: '4px',
                    border: 'none',
                    background: 'transparent',
                    color: 'var(--accent)',
                    fontSize: '12px',
                    cursor: 'pointer',
                    padding: 0,
                  }}
                  title={`打开 ${item.repo_url}`}
                >
                  <span className="mono">{item.subtitle}</span>
                  <ExternalLink size={12} />
                </button>
                {item.asset_size_bytes ? (
                  <span style={{ fontSize: '11px', color: 'var(--text-dim)' }}>
                    · 约 {formatBytes(item.asset_size_bytes)}
                  </span>
                ) : null}
              </div>
            </div>
          </div>

          <div style={{ display: 'flex', alignItems: 'center', gap: '8px', flexShrink: 0, flexWrap: 'wrap', justifyContent: 'flex-end' }}>
            {(item.installed || item.detected_locally) && (
              confirmUninstallId === item.id ? (
                <div style={{ display: 'inline-flex', alignItems: 'center', gap: '4px' }}>
                  <button
                    type="button"
                    disabled={Boolean(installingId || uninstallingId)}
                    onClick={() => handleUninstall(item)}
                    style={{
                      padding: '7px 11px',
                      borderRadius: '8px',
                      border: '1px solid #e11d48',
                      backgroundColor: '#e11d48',
                      color: '#ffffff',
                      fontSize: '12px',
                      fontWeight: 700,
                      cursor: 'pointer',
                    }}
                  >
                    确认卸载
                  </button>
                  <button
                    type="button"
                    onClick={() => setConfirmUninstallId(null)}
                    style={{
                      padding: '7px 10px',
                      borderRadius: '8px',
                      border: '1px solid var(--border)',
                      backgroundColor: 'var(--bg-tertiary)',
                      color: 'var(--text-muted)',
                      fontSize: '12px',
                      cursor: 'pointer',
                    }}
                  >
                    取消
                  </button>
                </div>
              ) : (
                <button
                  type="button"
                  disabled={Boolean(installingId || uninstallingId)}
                  onClick={() => setConfirmUninstallId(item.id)}
                  title="卸载此方案文件（自动创建备份，绝不删除您的 .custom.yaml 与自定义短语）"
                  style={{
                    display: 'inline-flex',
                    alignItems: 'center',
                    gap: '5px',
                    padding: '8px 11px',
                    borderRadius: '8px',
                    border: '1px solid rgba(244, 63, 94, 0.35)',
                    backgroundColor: 'rgba(244, 63, 94, 0.1)',
                    color: 'var(--accent-rose)',
                    fontSize: '12px',
                    fontWeight: 600,
                    cursor: installingId || uninstallingId ? 'not-allowed' : 'pointer',
                    opacity: installingId || uninstallingId ? 0.45 : 1,
                  }}
                >
                  {uninstallingId === item.id ? <RefreshCw size={13} className="spin" /> : <Trash2 size={13} />}
                  <span>{uninstallingId === item.id ? '卸载中...' : '卸载'}</span>
                </button>
              )
            )}

            {shouldCheckFirst && (
              <button
                type="button"
                disabled={Boolean(installingId || uninstallingId || checkingItemId)}
                onClick={() => handleInstallOrUpdate(item)}
                title={
                  isUntrackedLocal
                    ? '下载最新完整包覆盖并写入版本追踪记录（会自动保留 *.custom.yaml 与 custom_phrase.txt）'
                    : '强制重新下载并覆盖当前文件'
                }
                style={{
                  display: 'inline-flex',
                  alignItems: 'center',
                  gap: '4px',
                  padding: '8px 10px',
                  borderRadius: '8px',
                  border: isUntrackedLocal ? '1px solid var(--border-accent)' : '1px solid var(--border)',
                  backgroundColor: isUntrackedLocal ? 'var(--accent-glow)' : 'var(--bg-tertiary)',
                  color: isUntrackedLocal ? 'var(--accent)' : 'var(--text-muted)',
                  fontSize: '12px',
                  fontWeight: 600,
                  cursor: installingId || uninstallingId || checkingItemId ? 'not-allowed' : 'pointer',
                  opacity: installingId || uninstallingId || checkingItemId ? 0.45 : 1,
                }}
              >
                <Download size={13} />
                <span>{isUntrackedLocal ? '纳入追踪并更新' : '重装'}</span>
              </button>
            )}

            <button
              type="button"
              className={itemHasUpdate || !isSelectedInstalled ? 'btn-primary' : undefined}
              disabled={Boolean(installingId || uninstallingId || checkingItemId)}
              onClick={() =>
                shouldCheckFirst
                  ? handleCheckSingleItemUpdate(item)
                  : handleInstallOrUpdate(item)
              }
              style={
                itemHasUpdate || !isSelectedInstalled
                  ? {
                      display: 'inline-flex',
                      alignItems: 'center',
                      gap: '6px',
                      padding: '8px 16px',
                      borderRadius: '8px',
                      fontSize: '13px',
                      cursor: installingId || uninstallingId || checkingItemId ? 'not-allowed' : 'pointer',
                      opacity: (installingId && !isBusy) || uninstallingId ? 0.5 : 1,
                      flexShrink: 0,
                    }
                  : {
                      display: 'inline-flex',
                      alignItems: 'center',
                      gap: '6px',
                      padding: '8px 14px',
                      borderRadius: '8px',
                      border: '1px solid var(--border-accent)',
                      backgroundColor: 'var(--accent-glow)',
                      color: 'var(--accent)',
                      fontSize: '13px',
                      fontWeight: 600,
                      cursor: installingId || uninstallingId || checkingItemId ? 'not-allowed' : 'pointer',
                      opacity: (installingId && !isBusy) || uninstallingId ? 0.5 : 1,
                      flexShrink: 0,
                    }
              }
            >
              {isBusy || isCheckingThis ? (
                <RefreshCw size={14} className="spin" />
              ) : shouldCheckFirst ? (
                <RefreshCw size={14} />
              ) : (
                <Download size={14} />
              )}
              <span>{actionLabel}</span>
            </button>
          </div>
        </div>

        {/* 简介与标签 */}
        <div style={{ fontSize: '12.5px', color: 'var(--text-muted)', lineHeight: 1.6 }}>
          {item.description}
        </div>

        <div style={{ display: 'flex', alignItems: 'center', gap: '6px', flexWrap: 'wrap' }}>
          {item.tags.map((tag) => (
            <span
              key={tag}
              style={{
                fontSize: '11px',
                padding: '2px 8px',
                borderRadius: '4px',
                backgroundColor: 'var(--bg-tertiary)',
                color: 'var(--text-muted)',
                border: '1px solid var(--border)',
              }}
            >
              {tag}
            </span>
          ))}
        </div>

        {/* 万象多版本选择器 */}
        {isWanxiang && item.variants.length > 0 && renderWanxiangVariantPicker(item)}

        {/* Qwen3-14B 可选扩展词库选择器 */}
        {isDict && item.variants.length > 0 && renderDictVariantPicker(item)}

        {/* 版本对比与远程状态行 */}
        <div
          style={{
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'space-between',
            flexWrap: 'wrap',
            gap: '8px',
            paddingTop: '10px',
            borderTop: '1px solid var(--border-light)',
            fontSize: '12px',
            color: 'var(--text-dim)',
          }}
        >
          <div style={{ display: 'flex', alignItems: 'center', gap: '12px', flexWrap: 'wrap' }}>
            <span>
              本地状态：
              <strong style={{ color: 'var(--text-primary)' }}>
                {item.installed_version
                  ? `${item.installed_version}${
                      item.installed_variant && isWanxiang ? ` (${item.installed_variant})` : ''
                    }`
                  : item.detected_locally
                    ? '已检测到本地文件（未记录版本，可点击「纳入追踪并更新」）'
                    : '尚未安装'}
              </strong>
            </span>
            {item.latest_version && (
              <span>
                远程最新：
                <strong style={{ color: item.has_update ? 'var(--accent-amber)' : 'var(--accent-green)' }}>
                  {item.latest_version}
                </strong>
                {item.latest_updated_at ? ` (${formatDate(item.latest_updated_at)})` : ''}
              </span>
            )}
          </div>
          {item.check_error && (
            <span style={{ color: 'var(--accent-rose)', display: 'inline-flex', alignItems: 'center', gap: '4px' }}>
              <AlertCircle size={13} />
              {item.check_error}
            </span>
          )}
        </div>

        {/* 实时下载与解压进度条 */}
        {progress && (isBusy || progress.stage === 'done' || progress.stage === 'error') && (
          <div
            style={{
              padding: '10px 12px',
              borderRadius: '8px',
              backgroundColor: 'var(--bg-tertiary)',
              border:
                progress.stage === 'error'
                  ? '1px solid rgba(244, 63, 94, 0.4)'
                  : progress.stage === 'done'
                    ? '1px solid rgba(52, 211, 153, 0.4)'
                    : '1px solid var(--border-accent)',
              display: 'flex',
              flexDirection: 'column',
              gap: '6px',
            }}
          >
            <div style={{ display: 'flex', alignItems: 'center', justifyContent: 'space-between', fontSize: '12px' }}>
              <span
                style={{
                  color:
                    progress.stage === 'error'
                      ? 'var(--accent-rose)'
                      : progress.stage === 'done'
                        ? 'var(--accent-green)'
                        : 'var(--text-primary)',
                  fontWeight: 600,
                  display: 'inline-flex',
                  alignItems: 'center',
                  gap: '6px',
                }}
              >
                {progress.stage === 'done' && <CheckCircle2 size={14} />}
                {progress.stage === 'error' && <AlertCircle size={14} />}
                {progress.message}
              </span>
              {typeof progress.percent === 'number' && progress.stage === 'downloading' && (
                <span className="mono" style={{ color: 'var(--accent)', fontWeight: 700 }}>
                  {progress.percent}%
                </span>
              )}
            </div>
            {(isBusy || progress.stage === 'done') && (
              <div
                style={{
                  width: '100%',
                  height: '6px',
                  borderRadius: '999px',
                  backgroundColor: 'var(--bg-elevated)',
                  overflow: 'hidden',
                }}
              >
                <div
                  style={{
                    width: `${progress.stage === 'done' ? 100 : (progress.percent ?? 25)}%`,
                    height: '100%',
                    borderRadius: '999px',
                    backgroundColor:
                      progress.stage === 'done' ? 'var(--accent-green)' : 'var(--accent)',
                    transition: 'width 0.2s ease',
                  }}
                />
              </div>
            )}
          </div>
        )}
      </div>
    );
  };

  return (
    <div style={{ display: 'flex', flexDirection: 'column', gap: '20px' }}>
      {/* 顶部控制中心 */}
      <div
        className="glass-panel"
        style={{
          padding: '22px 24px',
          borderRadius: '16px',
          display: 'flex',
          flexDirection: 'column',
          gap: '16px',
        }}
      >
        <div
          style={{
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'space-between',
            flexWrap: 'wrap',
            gap: '12px',
          }}
        >
          <div style={{ display: 'flex', alignItems: 'center', gap: '12px' }}>
            <div
              style={{
                width: '42px',
                height: '42px',
                borderRadius: '12px',
                backgroundColor: 'var(--accent-glow)',
                color: 'var(--accent)',
                display: 'flex',
                alignItems: 'center',
                justifyContent: 'center',
                flexShrink: 0,
              }}
            >
              <Sparkles size={22} />
            </div>
            <div>
              <div style={{ display: 'flex', alignItems: 'center', gap: '10px', flexWrap: 'wrap' }}>
                <h2 style={{ fontSize: '18px', fontWeight: 800, color: 'var(--text-main)' }}>
                  开源拼音方案下载与更新中心
                </h2>
                {updateAvailableCount > 0 && (
                  <span
                    style={{
                      fontSize: '11px',
                      fontWeight: 700,
                      padding: '2px 9px',
                      borderRadius: '10px',
                      backgroundColor: 'rgba(251, 191, 36, 0.16)',
                      color: 'var(--accent-amber)',
                      border: '1px solid rgba(251, 191, 36, 0.35)',
                    }}
                  >
                    {updateAvailableCount} 项有更新
                  </span>
                )}
              </div>
              <div style={{ fontSize: '12px', color: 'var(--text-dim)', marginTop: '3px' }}>
                一键下载并安全解压至 Rime 用户文件夹（自动创建安装前备份，严密保留您的 <code className="mono">*.custom.yaml</code> 与自定义短语）
              </div>
            </div>
          </div>

          <div style={{ display: 'flex', alignItems: 'center', gap: '8px', flexWrap: 'wrap' }}>
            {userDir && (
              <button
                type="button"
                onClick={() => invoke('open_in_explorer', { path: userDir })}
                style={{
                  display: 'inline-flex',
                  alignItems: 'center',
                  gap: '6px',
                  padding: '8px 12px',
                  borderRadius: '8px',
                  border: '1px solid var(--border)',
                  backgroundColor: 'var(--bg-tertiary)',
                  color: 'var(--text-primary)',
                  fontSize: '12px',
                  fontWeight: 600,
                  cursor: 'pointer',
                }}
              >
                <FolderOpen size={14} />
                打开用户目录
              </button>
            )}
            <button
              type="button"
              className="btn-primary"
              disabled={checkingUpdates || Boolean(installingId)}
              onClick={handleCheckUpdates}
              style={{
                display: 'inline-flex',
                alignItems: 'center',
                gap: '6px',
                padding: '8px 16px',
                borderRadius: '8px',
                fontSize: '13px',
                cursor: checkingUpdates || installingId ? 'not-allowed' : 'pointer',
              }}
            >
              <RefreshCw size={14} className={checkingUpdates ? 'spin' : ''} />
              <span>{checkingUpdates ? '正在检查 GitHub 更新...' : '检查全部更新'}</span>
            </button>
          </div>
        </div>

        {/* 下载源与部署行为设置行 */}
        <div
          style={{
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'space-between',
            flexWrap: 'wrap',
            gap: '14px',
            padding: '12px 14px',
            borderRadius: '10px',
            backgroundColor: 'var(--bg-tertiary)',
            border: '1px solid var(--border)',
          }}
        >
          <div style={{ display: 'flex', alignItems: 'center', gap: '10px', flexWrap: 'wrap' }}>
            <span
              style={{
                display: 'inline-flex',
                alignItems: 'center',
                gap: '5px',
                fontSize: '12px',
                fontWeight: 600,
                color: 'var(--text-main)',
              }}
            >
              <Globe size={14} color="var(--accent)" />
              下载镜像源：
            </span>
            <div style={{ display: 'inline-flex', gap: '4px', flexWrap: 'wrap' }}>
              {MIRROR_PRESETS.map((m) => {
                const active = mirrorPreset === m.id;
                return (
                  <button
                    key={m.id}
                    type="button"
                    onClick={() => setMirrorPreset(m.id)}
                    style={{
                      padding: '4px 10px',
                      borderRadius: '6px',
                      border: active ? '1px solid var(--border-accent)' : '1px solid var(--border)',
                      backgroundColor: active ? 'var(--accent-glow)' : 'var(--bg-card)',
                      color: active ? 'var(--accent)' : 'var(--text-muted)',
                      fontSize: '12px',
                      fontWeight: active ? 700 : 500,
                      cursor: 'pointer',
                    }}
                  >
                    {m.label}
                  </button>
                );
              })}
            </div>
            {mirrorPreset === 'custom' && (
              <input
                type="text"
                className="mono"
                value={customMirror}
                onChange={(e) => setCustomMirror(e.target.value)}
                placeholder="如 https://ghfast.top/"
                style={{
                  width: '210px',
                  padding: '4px 10px',
                  borderRadius: '6px',
                  fontSize: '12px',
                  outline: 'none',
                }}
              />
            )}
          </div>

          <div style={{ display: 'flex', alignItems: 'center', gap: '18px', flexWrap: 'wrap' }}>
            <div style={{ display: 'flex', alignItems: 'center', gap: '8px' }} title="安装新拼音方案前自动清理其它旧方案释放的文件（不删除语言模型与所有 .custom.yaml / 自定义短语）">
              <span style={{ fontSize: '12px', color: 'var(--text-muted)' }}>
                干净切换（安装前清理旧方案）
              </span>
              <label className="toggle-switch">
                <input
                  type="checkbox"
                  checked={cleanOthers}
                  onChange={(e) => setCleanOthers(e.target.checked)}
                />
                <span className="slider"></span>
              </label>
            </div>

            <div style={{ display: 'flex', alignItems: 'center', gap: '8px' }}>
              <span style={{ fontSize: '12px', color: 'var(--text-muted)' }}>
                安装后自动重新部署
              </span>
              <label className="toggle-switch">
                <input
                  type="checkbox"
                  checked={autoDeploy}
                  onChange={(e) => setAutoDeploy(e.target.checked)}
                />
                <span className="slider"></span>
              </label>
            </div>
          </div>
        </div>

        {/* 安全提示与上次检查时间 */}
        <div
          style={{
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'space-between',
            flexWrap: 'wrap',
            gap: '8px',
            fontSize: '12px',
            color: 'var(--text-dim)',
          }}
        >
          <span style={{ display: 'inline-flex', alignItems: 'center', gap: '6px' }}>
            <ShieldCheck size={14} color="var(--accent-green)" />
            解压自动保护：已存在的 <code className="mono">*.custom.yaml</code>、<code className="mono">custom_phrase.txt</code> 与 <code className="mono">*.userdb</code> 不会被覆盖；如网络较慢可切换上方 GitHub 镜像加速。
          </span>
          {lastCheckedAt && <span>上次检查：{lastCheckedAt}</span>}
        </div>
      </div>

      {/* 方案卡片区 */}
      {loading ? (
        <div
          className="glass-panel"
          style={{ padding: '40px', borderRadius: '14px', textAlign: 'center', color: 'var(--text-dim)' }}
        >
          正在扫描本地已安装方案...
        </div>
      ) : (
        <>
          <div style={{ display: 'grid', gridTemplateColumns: '1fr', gap: '14px' }}>
            {schemaItems.map(renderCard)}
          </div>

          {/* 语法语言模型专区 */}
          {grammarItems.length > 0 && (
            <div style={{ display: 'flex', flexDirection: 'column', gap: '10px' }}>
              <div style={{ display: 'flex', alignItems: 'center', gap: '8px', paddingLeft: '4px', flexWrap: 'wrap' }}>
                <Cpu size={16} color="var(--accent-purple)" />
                <span style={{ fontSize: '14px', fontWeight: 700, color: 'var(--text-main)' }}>
                  Octagram 语法语言模型下载（可按体积与场景自由选用）
                </span>
                <span style={{ fontSize: '12px', color: 'var(--text-dim)' }}>
                  下载后可在「拼音方案与词库 → Octagram 上下文语言模型」中自由切换启用
                </span>
              </div>
              <div style={{ display: 'grid', gridTemplateColumns: '1fr', gap: '14px' }}>
                {grammarItems.map(renderCard)}
              </div>
            </div>
          )}

          {/* Qwen3-14B 校准扩展词库专区 */}
          {dictItems.length > 0 && (
            <div style={{ display: 'flex', flexDirection: 'column', gap: '10px' }}>
              <div style={{ display: 'flex', alignItems: 'center', gap: '8px', paddingLeft: '4px', flexWrap: 'wrap' }}>
                <BookMarked size={16} color="var(--accent-green)" />
                <span style={{ fontSize: '14px', fontWeight: 700, color: 'var(--text-main)' }}>
                  可选扩展词库（Qwen 校准词库 / 白霜细胞词库）
                </span>
                <span style={{ fontSize: '12px', color: 'var(--text-dim)' }}>
                  下载解压至 <code className="mono">custom_dicts/</code> 后，可在「拼音方案与词库 → 自定义外挂词库」中按需勾选挂载
                </span>
              </div>
              <div style={{ display: 'grid', gridTemplateColumns: '1fr', gap: '14px' }}>
                {dictItems.map(renderCard)}
              </div>
            </div>
          )}

          {/* 可选 Lua 增强插件专区 */}
          {pluginItems.length > 0 && (
            <div style={{ display: 'flex', flexDirection: 'column', gap: '10px' }}>
              <div style={{ display: 'flex', alignItems: 'center', gap: '8px', paddingLeft: '4px', flexWrap: 'wrap' }}>
                <Puzzle size={16} color="var(--accent-amber)" />
                <span style={{ fontSize: '14px', fontWeight: 700, color: 'var(--text-main)' }}>
                  可选 Lua 增强插件（默认关闭，按需安装）
                </span>
                <span style={{ fontSize: '12px', color: 'var(--text-dim)' }}>
                  安装至 <code className="mono">lua/&lt;插件&gt;/</code> 后，前往「拼音方案与词库」开启并配置偏好
                </span>
              </div>
              <div style={{ display: 'grid', gridTemplateColumns: '1fr', gap: '14px' }}>
                {pluginItems.map(renderCard)}
              </div>
            </div>
          )}
        </>
      )}
    </div>
  );
};
