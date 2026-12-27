export default defineNuxtConfig({
  compatibilityDate: '2024-11-01',
  devtools: { enabled: true },
  modules: ['@nuxtjs/tailwindcss'],
  runtimeConfig: {
    public: {
      apiBase: process.env.NUXT_PUBLIC_API_BASE || 'http://localhost:8080/api',
    },
  },
  css: ['leaflet/dist/leaflet.css'],
  app: {
    head: {
      title: 'si-municipalities · Odprti podatki slovenskih občin',
      htmlAttrs: { lang: 'sl' },
      meta: [
        { charset: 'utf-8' },
        { name: 'viewport', content: 'width=device-width, initial-scale=1' },
        {
          name: 'description',
          content:
            'Pregleden prikaz javno dostopnih podatkov za vseh 212 slovenskih občin (SURS, Erar/UJP, eJN, GURS).',
        },
      ],
    },
  },
  typescript: {
    strict: true,
  },
})
