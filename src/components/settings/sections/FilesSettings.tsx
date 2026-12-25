import { useState } from "react";
import { commands } from "../../../bindings";
import { useTranslation } from "../../../i18n";
import { Button, Field, Status, Switch } from "../../common/Controls";
import PathSelector from "../PathSelector";
import ProgressBar from "../../home/ProgressBar";
import ErrorNotice from "../../common/ErrorNotice";
import { gameTaskForDir, useTaskStore, taskActive } from "../../../stores/taskStore";

export interface FilesSettingsProps {
  form: Record<string, any>;
  onChange: (key: string, value: any) => void;
  confirm: (dialog: { title: string; message: string; label: string; danger?: boolean; run: () => void }) => void;
  onSync: () => Promise<void>;
  busy?: boolean;
  pathsChanged?: boolean;
}

export default function FilesSettings({
  form,
  onChange,
  confirm,
  onSync,
  busy,
  pathsChanged,
}: FilesSettingsProps) {
  const { t } = useTranslation();
  const { tasks, start, stop } = useTaskStore();
  const [error, setError] = useState<any>(null),
    [working, setWorking] = useState(false);
  const task = gameTaskForDir(
    tasks.game,
    form.server === "cn" ? form.game_cn_official_dir : form.game_dir,
  );
  const activeInstalledVersion =
    form.server === "cn" ? form.cn_installed_version : form.installed_version;
  const uninstall = async () => {
    setWorking(true);
    setError(null);
    try {
      const res = await commands.uninstallGame();
      if (res.status === "error") throw new Error(res.error);
      await onSync();
    } catch (e) {
      setError(e);
    } finally {
      setWorking(false);
    }
  };
  const check = async () => {
    setError(null);
    try {
      const res = await commands.getGameVersion();
      if (res.status === "error") throw new Error(res.error);
      confirm({
        title: t("settings.integrity.name"),
        message: t("settings.integrity.confirm", {
          installed: activeInstalledVersion || "—",
          latest: res.data?.version || "—",
        }),
        label: t("settings.integrity.button"),
        run: () => start("integrity"),
      });
    } catch (e) {
      setError(e);
    }
  };
  const repaired = Number(task?.result?.repaired) || 0;
  return (
    <>
      <div className="setting-field">
        <span className="path-group__title">{t("settings.gameDir")}</span>
        <div className="path-group">
          <PathSelector
            label={t("ui.serverGlobal")}
            value={form.game_dir}
            placeholder="~/Games/ArknightsEndfield"
            onChange={(v) => onChange("game_dir", v)}
            disabled={busy}
          />
          <PathSelector
            label={t("ui.serverCn")}
            value={form.game_cn_official_dir || ""}
            placeholder="~/Games/ArknightsEndfieldCN"
            onChange={(v) => onChange("game_cn_official_dir", v)}
            disabled={busy}
          />
        </div>
      </div>
      <h3>{t("ui.downloadSettings")}</h3>
      <div className="setting-row">
        <span>{t("settings.speedLimit")}</span>
        <div className="settings-speed">
          <select
            aria-label={t("settings.speedLimit")}
            value={form.download_speed_limit > 0 ? "limited" : "unlimited"}
            onChange={(e) =>
              onChange(
                "download_speed_limit",
                e.target.value === "unlimited" ? 0 : 10 * 1024 * 1024,
              )
            }
          >
            <option value="unlimited">{t("ui.unlimited")}</option>
            <option value="limited">{t("ui.limit")}</option>
          </select>
          {form.download_speed_limit > 0 && (
            <>
              <input
                type="number"
                min="0.01"
                step="0.01"
                aria-label={t("settings.speedLimit")}
                value={+(form.download_speed_limit / 1024 / 1024).toFixed(2)}
                onChange={(e) =>
                  onChange(
                    "download_speed_limit",
                    Math.max(
                      1,
                      Math.round(
                        (Number(e.target.value) || 0.01) * 1024 * 1024,
                      ),
                    ),
                  )
                }
              />
              <small>MB/s</small>
            </>
          )}
        </div>
      </div>
      <Switch
        label={t("settings.inhibitSleep.name")}
        note={t("settings.inhibitSleep.desc")}
        checked={form.inhibit_sleep_on_download !== false}
        onChange={(v) => onChange("inhibit_sleep_on_download", v)}
      />
      <div className="setting-row">
        <span>{t("settings.integrity.name")}</span>
        <Button
          icon="refresh"
          onClick={check}
          disabled={
            busy || pathsChanged || working || !activeInstalledVersion
          }
        >
          {t("settings.integrity.button")}…
        </Button>
      </div>
      {task && (taskActive(task) || task.status === "paused") && (
        <div className="settings-transfer">
          <ProgressBar
            progress={task.progress}
            paused={task.status === "paused"}
            stopping={["pausing", "cancelling"].includes(task.status)}
            onResume={
              task.status === "paused" && !pathsChanged
                ? () => start(task.kind)
                : undefined
            }
            onPause={
              taskActive(task) && task.progress?.stage !== "extracting"
                ? () => stop("game").catch(setError)
                : undefined
            }
          />
        </div>
      )}
      {task?.kind === "integrity" && task.status === "completed" && (
        <Status kind="success">
          {t(
            repaired > 0
              ? "settings.integrity.resultRepaired"
              : "settings.integrity.resultOk",
            {
              checked: Number(task.result?.checked) || 0,
              repaired,
            },
          )}
        </Status>
      )}
      <ErrorNotice
        title={t("errors.integrityFailed")}
        error={error || task?.error}
      />
      <details className="ui-details">
        <summary>{t("ui.advanced")}</summary>
        <div className="ui-details__body">
          <PathSelector
            label={t("settings.downloadDir")}
            value={form.download_dir}
            onChange={(v) => onChange("download_dir", v)}
            disabled={busy}
          />
          <Field label={t("settings.maxConcurrent")}>
            {(id) => (
              <select
                id={id}
                value={form.download_max_concurrent || 4}
                onChange={(e) =>
                  onChange("download_max_concurrent", Number(e.target.value))
                }
              >
                {Array.from({ length: 8 }, (_, i) => (
                  <option key={i} value={i + 1}>
                    {i + 1}
                  </option>
                ))}
              </select>
            )}
          </Field>
          <div className="setting-row">
            <span>{t("settings.repair.name")}</span>
            <Button
              disabled={busy || pathsChanged || working}
              onClick={() =>
                confirm({
                  title: t("settings.repair.name"),
                  message: t("settings.repair.confirm"),
                  label: t("settings.repair.button"),
                  run: () => start("repair"),
                })
              }
            >
              {t("settings.repair.button")}…
            </Button>
          </div>
          <div className="setting-row">
            <span>{t("settings.uninstall.name")}</span>
            <Button
              variant="danger"
              disabled={
                busy || pathsChanged || working || !activeInstalledVersion
              }
              onClick={() =>
                confirm({
                  title: t("settings.uninstall.name"),
                  message: t("settings.uninstall.confirm"),
                  label: t("settings.uninstall.button"),
                  danger: true,
                  run: uninstall,
                })
              }
            >
              {t("settings.uninstall.button")}…
            </Button>
          </div>
        </div>
      </details>
    </>
  );
}
