import { globSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { expect, test } from "vitest";
import { COPY } from "../src/copy";
import { homeOf, LOCALES } from "../src/locales";
import { render, sitemap } from "../src/pages";

const root = join(import.meta.dirname, "../src");
const FILES = globSync("**/*.html", { cwd: root }).map((file) => `/${file}`);
/** 公開したときの URL */
const urlOf = (file: string) => file.replace(/(index)?\.html$/, "");
const PAGES = new Map(
  FILES.map((file) => [urlOf(file), render(file, readFileSync(join(root, file), "utf8"))]),
);
const HOMES = LOCALES.map((locale) => [locale, PAGES.get(homeOf(locale)) ?? ""] as const);

const values = (html: string, attribute: string) =>
  [...html.matchAll(new RegExp(` ${attribute}="([^"]*)"`, "g"))].map((match) => match[1]);

test.each([...PAGES])("%s のリンクの先がある", (_, html) => {
  const links = [...html.matchAll(/<a [^>]*href="(\/[^"]*)"/g)].map((match) => match[1]);
  const broken = links.filter((link) => {
    const [path, id] = link.split("#");
    const page = PAGES.get(path);
    return page === undefined || (id !== undefined && !values(page, "id").includes(id));
  });
  expect(links).not.toEqual([]);
  expect(broken).toEqual([]);
});

test.each([...PAGES])("%s で使う画像とファイルがある", (_, html) => {
  const files = [...values(html, "src"), ...values(html, "href")].filter((path) =>
    path.startsWith("/assets/"),
  );
  // 日本語のフォントは、書き出すときに作る。
  const missing = files.filter(
    (file) => !file.startsWith("/assets/fonts/") && globSync(join(root, file)).length === 0,
  );
  expect(missing).toEqual([]);
});

test.each(HOMES)("%s のトップページから、ほかの言語に切り替えられる", (locale, html) => {
  expect(html).toContain(`<html lang="${locale}">`);
  for (const other of LOCALES) {
    expect(html).toContain(`hrefLang="${other}" href="https://shoherd.pages.dev${homeOf(other)}"`);
    expect(html).toContain(`<a href="${homeOf(other)}" lang="${other}"`);
  }
});

test.each(HOMES)("%s の SNS 用の画像がある", (locale) => {
  expect(globSync(join(root, `../public/og/${locale}.jpg`))).toHaveLength(1);
});

test.each(HOMES)("%s のトップページの中身を、検索に伝える", (locale, html) => {
  const [, data] = html.match(/<script type="application\/ld\+json">(.*?)<\/script>/) ?? [];
  expect(JSON.parse(data)).toMatchObject({
    "@type": "SoftwareApplication",
    url: `https://shoherd.pages.dev${homeOf(locale)}`,
    inLanguage: locale,
  });
});

test.each(HOMES)("%s のトップページに、よくある質問と答えがすべて載る", (locale, html) => {
  const { items } = COPY[locale].faq;
  expect(items).toHaveLength(COPY.en.faq.items.length);
  const text = html.replaceAll("&#x27;", "'").replaceAll("&quot;", '"');
  for (const { question, answer } of items) {
    expect(text).toContain(`<h3>${question}</h3></summary><p>${answer}</p>`);
  }
});

test("検索に出すページだけを sitemap に載せる", () => {
  const listed = [
    ...sitemap("2026-12-28").matchAll(/<loc>https:\/\/shoherd\.pages\.dev(.*?)<\/loc>/g),
  ];
  const indexed = [...PAGES].filter(([, html]) => !html.includes("noindex")).map(([url]) => url);
  expect(listed.map((match) => match[1]).toSorted()).toEqual(indexed.toSorted());
});
