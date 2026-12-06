import { exit } from "node:process";

const key = "b0c06d0b64daf4054dc443073d98e2f2";
const site = process.env.NEXT_PUBLIC_SITE_URL ?? "https://www.blossm.sh";

const sitemap = await fetch(`${site}/sitemap.xml`);
if (!sitemap.ok) {
  throw new Error(`The sitemap of ${site} answered ${sitemap.status}`);
}
const urls = [...(await sitemap.text()).matchAll(/<loc>([^<]+)<\/loc>/g)].map((match) => match[1]);

const response = await fetch("https://api.indexnow.org/indexnow", {
  method: "POST",
  headers: { "Content-Type": "application/json; charset=utf-8" },
  body: JSON.stringify({
    host: new URL(site).host,
    key,
    keyLocation: `${site}/${key}.txt`,
    urlList: urls,
  }),
});

console.log(`IndexNow answered ${response.status} for ${urls.length} addresses of ${site}`);
if (!response.ok) {
  exit(1);
}
