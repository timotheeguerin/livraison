import starlight from "@astrojs/starlight";
import { defineConfig } from "astro/config";

export default defineConfig({
  site: "https://timotheeguerin.github.io",
  base: "/livraison",
  integrations: [
    starlight({
      title: "Livraison",
      description:
        "Turn a command-line binary into Debian, RPM, and Windows installers plus one-line install scripts, from any operating system.",
      logo: { src: "./src/assets/logo.svg" },
      customCss: ["./src/styles/custom.css"],
      social: [{ icon: "github", label: "GitHub", href: "https://github.com/timotheeguerin/livraison" }],
      editLink: {
        baseUrl: "https://github.com/timotheeguerin/livraison/edit/main/website/",
      },
      sidebar: [
        { label: "Getting started", items: ["getting-started"] },
        { label: "Guides", items: [{ autogenerate: { directory: "guides" } }] },
        { label: "Reference", items: [{ autogenerate: { directory: "reference" } }] },
        { label: "Contributing", items: [{ autogenerate: { directory: "contributing" } }] },
      ],
    }),
  ],
});
