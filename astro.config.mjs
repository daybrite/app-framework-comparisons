import { defineConfig, passthroughImageService } from 'astro/config';

export default defineConfig({
  site: 'https://daybrite.github.io',
  base: '/app-framework-comparisons',
  trailingSlash: 'always',
  image: { service: passthroughImageService() },
  markdown: { shikiConfig: { theme: 'github-light' } },
});
