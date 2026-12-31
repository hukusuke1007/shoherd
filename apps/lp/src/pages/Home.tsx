import { COPY } from "../copy";
import { homeOf, LOCALES, type Locale } from "../locales";
import { AppWindow } from "../parts/AppWindow";
import { Files } from "../parts/Files";
import { Footer } from "../parts/Footer";
import { Header } from "../parts/Header";
import { IconChoices } from "../parts/IconChoices";
import { Apple, GitHub } from "../parts/icons";
import { Load } from "../parts/Load";
import { Looks } from "../parts/Looks";
import { Phrases, Sentences } from "../parts/Phrases";
import { Sheep } from "../parts/Sheep";
import { Sounds } from "../parts/Sounds";
import { ToolIcon, toolName, TOOLS } from "../parts/Tool";
import { Weight } from "../parts/Weight";
import { MEMORY } from "../shared/memory";
import { LINKS, ORIGIN } from "../site";
import { Page } from "./Page";

const VERSIONS = Object.fromEntries(LOCALES.map((locale) => [locale, homeOf(locale)]));

const DownloadButton = ({ label }: { label: string }) => (
  <a className="button" href={LINKS.download}>
    <Apple />
    {label}
  </a>
);

const GitHubButton = ({ label }: { label: string }) => (
  <a className="button line" href={LINKS.repository}>
    <GitHub />
    {label}
  </a>
);

type WordsProps = { title: string; body: string };
/** 見出しと、その説明 */
const Words = ({ title, body }: WordsProps) => (
  <div className="words">
    <h2>
      <Phrases>{title}</Phrases>
    </h2>
    <p>{body}</p>
  </div>
);

export function Home({ locale }: { locale: Locale }) {
  const copy = COPY[locale];
  const { app, sections } = copy;
  return (
    <Page
      locale={locale}
      title={copy.title}
      description={copy.description}
      path={homeOf(locale)}
      versions={VERSIONS}
      about={{
        "@context": "https://schema.org",
        "@type": "SoftwareApplication",
        name: "ShoHerd",
        description: copy.description,
        url: ORIGIN + homeOf(locale),
        inLanguage: locale,
        applicationCategory: "DeveloperApplication",
        operatingSystem: "macOS, Linux",
        offers: { "@type": "Offer", price: 0, priceCurrency: "USD" },
        downloadUrl: LINKS.download,
        license: LINKS.license,
        sameAs: LINKS.repository,
      }}
    >
      <Header locale={locale} copy={copy} versions={VERSIONS} />
      <main>
        <section className="hero">
          <h1>
            {copy.h1.map((line) => (
              <span key={line}>{line}</span>
            ))}
          </h1>
          <p className="lead">
            <Sentences>{copy.lead}</Sentences>
          </p>
          <div className="actions">
            <DownloadButton label={copy.downloadForMac} />
            <GitHubButton label={copy.viewOnGitHub} />
          </div>
          <p className="note">
            {copy.note} <a href={LINKS.install}>{copy.linux}</a>
          </p>
          <AppWindow locale={locale} app={app} title={sections.running.title} />
        </section>

        <section className="wrap tools" id="tools" aria-label={copy.nav.tools}>
          <ul>
            {TOOLS.map((id) => (
              <li key={id}>
                <ToolIcon id={id} />
                {toolName(id)}
              </li>
            ))}
          </ul>
        </section>

        <Looks locale={locale} />

        <section className="wrap panel">
          <Words {...sections.load} />
          <Load locale={locale} app={app} stages={copy.stages} />
        </section>

        <section className="wrap on-files">
          <Words {...sections.files} />
          <div className="scene">
            <Sheep nod={6} />
            <Files locale={locale} app={app} heading={copy.folders} />
          </div>
        </section>

        <div className="wrap cards">
          <section>
            <Sounds locale={locale} app={app} prompts={copy.sounds} />
            <Words {...sections.sound} />
          </section>
          <section>
            <IconChoices choices={copy.icons} />
            <Words {...sections.icons} />
          </section>
        </div>

        <section className="wrap light">
          <div className="words">
            <h2>
              <Phrases>{sections.light.title}</Phrases>
            </h2>
            <p>
              {sections.light.body
                .replace("{closed}", String(MEMORY.closed))
                .replace("{open}", String(MEMORY.open))}
            </p>
          </div>
          <Weight weight={copy.weight} />
        </section>

        <section className="wrap private">
          <Words {...sections.privacy} />
        </section>

        <section className="wrap faq" id="faq">
          <h2>{copy.faq.title}</h2>
          <div>
            {copy.faq.items.map(({ question, answer }) => (
              <div className="question" key={question}>
                <h3>{question}</h3>
                <p>{answer}</p>
              </div>
            ))}
          </div>
        </section>

        <section className="end">
          <Sheep pace={0.5} />
          <h2>
            {copy.end.map((line) => (
              <span key={line}>
                <Phrases>{line}</Phrases>
              </span>
            ))}
          </h2>
          <div className="actions">
            <DownloadButton label={copy.downloadForMac} />
            <GitHubButton label={copy.viewOnGitHub} />
          </div>
        </section>
      </main>
      <Footer locale={locale} copy={copy} />
    </Page>
  );
}
