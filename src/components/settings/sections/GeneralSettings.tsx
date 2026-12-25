import { useTranslation } from "../../../i18n";
import { Field, Switch } from "../../common/Controls";
import Icon from "../../common/Icon";
import LanguageSelector from "../LanguageSelector";

export interface GeneralSettingsProps {
  form: Record<string, any>;
  onChange: (key: string, value: any) => void;
  autostart?: boolean | null;
  onAutostart: (enabled: boolean) => void;
  autoError?: string | null;
  busy?: boolean;
}

export default function GeneralSettings({
  form,
  onChange,
  autostart,
  onAutostart,
  autoError,
  busy,
}: GeneralSettingsProps) {
  const { t } = useTranslation();
  const action = form.on_launch_action === "nothing" ? "nothing" : "hide";
  return (
    <>
      <Field label={t("settings.language")}>
        {(id) => (
          <LanguageSelector
            id={id}
            value={form.language}
            onChange={(value) => onChange("language", value)}
          />
        )}
      </Field>
      <Field label={t("ui.server")}>
        {(id) => (
          <select
            id={id}
            className="language-selector"
            value={form.server || "global"}
            disabled={busy}
            onChange={(e) => onChange("server", e.target.value)}
          >
            <option value="global">{t("ui.serverGlobal")} (GRYPHLINK)</option>
            <option value="cn">{t("ui.serverCn")} (鹰角启动器)</option>
          </select>
        )}
      </Field>
      <Field
        label={t("ui.contentSource")}
        hint={
          form.content_source === "cn"
            ? t("ui.contentSourceCnHint")
            : undefined
        }
      >
        {(id) => (
          <select
            id={id}
            className="language-selector"
            value={form.content_source || "global"}
            onChange={(e) => onChange("content_source", e.target.value)}
          >
            <option value="global">{t("ui.serverGlobal")} (GRYPHLINK)</option>
            <option value="cn">{t("ui.serverCn")} (鹰角启动器)</option>
          </select>
        )}
      </Field>
      <h3>{t("settings.afterLaunch")}</h3>
      <div className="settings-choices">
        {["hide", "nothing"].map((value) => (
          <button
            key={value}
            className="settings-choice"
            aria-pressed={action === value}
            onClick={() => onChange("on_launch_action", value)}
          >
            <Icon name={value === "hide" ? "minus" : "monitor"} size={30} />
            <span>{t(value === "hide" ? "ui.afterHide" : "ui.afterKeep")}</span>
            {action === value && <Icon name="check" size={16} />}
          </button>
        ))}
      </div>
      <Switch
        label={t("ui.autostart")}
        checked={!!autostart}
        onChange={onAutostart}
        disabled={autostart == null}
        note={autoError}
      />
      <Switch
        label={t("settings.discord.name")}
        checked={form.use_discord_rpc}
        onChange={(v) => onChange("use_discord_rpc", v)}
      />
    </>
  );
}
