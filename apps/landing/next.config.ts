import type { NextConfig } from "next";

const configuration: NextConfig = {
  cacheComponents: true,
  partialPrefetching: true,
  reactCompiler: true,
  poweredByHeader: false,
  turbopack: {
    rules: {
      "*.css": {
        loaders: ["@tailwindcss/turbopack"],
        as: "*.css",
      },
      "README.md": {
        type: "text",
      },
    },
  },
};

export default configuration;
