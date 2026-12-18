import starlight from "@astrojs/starlight";
import { defineConfig } from "astro/config";

export default defineConfig({
  site: "https://timotheeguerin.github.io",
  base: "/livraison",
  integrations: [
    starlight({
      title: "Livraison",
      description: "Build installers for command-line binaries.",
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
