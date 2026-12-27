<template>
  <div class="min-h-screen bg-slate-50 text-slate-900 flex flex-col">
    <header class="bg-white border-b border-slate-200 sticky top-0 z-30">
      <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 h-16 flex items-center justify-between gap-4">
        <NuxtLink to="/" class="flex items-center gap-3 group">
          <div class="w-9 h-9 rounded-lg bg-emerald-600 text-white flex items-center justify-center font-bold text-sm shadow-sm group-hover:bg-emerald-700 transition-colors">
            SI
          </div>
          <div>
            <div class="font-semibold text-slate-900 leading-tight">si-municipalities</div>
            <div class="text-xs text-slate-500">Odprti podatki slovenskih občin · MVP</div>
          </div>
        </NuxtLink>

        <nav class="flex items-center gap-4 text-sm">
          <NuxtLink
            to="/"
            class="px-3 py-1.5 rounded-md font-medium text-slate-600 hover:text-slate-900 hover:bg-slate-100 transition-colors"
            active-class="bg-emerald-50 text-emerald-700 hover:bg-emerald-50 hover:text-emerald-700"
          >
            Pregled občin
          </NuxtLink>
          <span class="hidden sm:inline-flex items-center gap-1.5 px-2.5 py-1 rounded-full text-xs font-medium bg-slate-100 text-slate-600 border border-slate-200">
            <span class="w-1.5 h-1.5 rounded-full bg-emerald-500" />
            Viri: SURS · Erar/UJP · eJN · GURS
          </span>
        </nav>
      </div>
    </header>

    <main class="flex-1 max-w-7xl w-full mx-auto px-4 sm:px-6 lg:px-8 py-8">
      <slot />
    </main>

    <footer class="border-t border-slate-200 bg-white mt-12">
      <div class="max-w-7xl mx-auto px-4 sm:px-6 lg:px-8 py-5 flex flex-col sm:flex-row items-center justify-between gap-2 text-xs text-slate-500">
        <div>
          <strong>si-municipalities</strong> (MVP) — izključno javno dostopni odprti podatki.
        </div>
        <div>
          Trenutno so prikazani vzorčni (seed) podatki za 5 občin. ETL zajemalniki sledijo po potrditvi.
        </div>
      </div>
    </footer>
  </div>
</template>
