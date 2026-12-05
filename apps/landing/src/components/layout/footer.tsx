import { author } from "@/lib/seo/site";
import { FooterColumn } from "./column";
import { footerColumns } from "./links";

export function Footer() {
  return (
    <footer className="w-full bg-card px-5 pt-16 pb-10">
      <div className="mx-auto w-full max-w-site">
        <nav aria-label="Footer" className="grid grid-cols-2 gap-x-4 gap-y-10 md:grid-cols-5">
          {footerColumns.map((column) => (
            <FooterColumn key={column.title} column={column} />
          ))}
        </nav>
        <div className="mt-16 flex flex-col gap-4 border-t border-line-soft pt-6 text-small text-ink-secondary sm:flex-row sm:items-center sm:justify-between">
          <p>
            © 2026 Blossom · Open source under MIT · Built by{" "}
            <a
              href={author.url}
              target="_blank"
              rel="noopener noreferrer"
              className="text-ink hover:text-ink-secondary"
            >
              {author.name}
            </a>
          </p>
          <span className="self-start rounded-full border border-line px-3 py-1 text-caption text-ink-secondary sm:self-auto">
            macOS 14+ · Apple Silicon
          </span>
        </div>
      </div>
    </footer>
  );
}
