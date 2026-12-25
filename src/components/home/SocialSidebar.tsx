import { openUrl } from "@tauri-apps/plugin-opener";
import { useTranslation } from "../../i18n";
import SocialIcon from "./SocialIcons";
import launcherIcon from "../../assets/launcher-icon.png";
import { Sidebar } from "../../bindings";
import "./SocialSidebar.css";

export default function SocialSidebar({ sidebars = [] }: { sidebars?: Sidebar[] }) {
  const { t } = useTranslation();
  return (
    <aside className="social-sidebar">
      <img
        className="social-sidebar__app-icon"
        src={launcherIcon}
        alt="LLauncher"
        title="LLauncher"
        draggable={false}
      />
      <nav className="social-sidebar__links" aria-label={t("ui.community")}>
        {sidebars.map((item, i) => {
          const url = item.jump_url ||
            (item.sidebar_labels?.length === 1 && item.sidebar_labels[0].jump_url);
          if (!url) return null;
          const label =
            item.sidebar_labels?.[0]?.content ||
            item.media ||
            t("ui.community");
          return (
            <a
              key={`${url}-${i}`}
              href={url}
              aria-label={label}
              title={label}
              onClick={(event) => {
                event.preventDefault();
                openUrl(url).catch(console.error);
              }}
            >
              <span aria-hidden="true">
                <SocialIcon media={item.media} />
              </span>
            </a>
          );
        })}
      </nav>
    </aside>
  );
}
