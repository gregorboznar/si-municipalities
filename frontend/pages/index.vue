<template>
  <div class="space-y-6">
    <!-- Naslov in kratek uvod -->
    <section class="flex flex-col md:flex-row md:items-end md:justify-between gap-4">
      <div>
        <h1 class="text-2xl sm:text-3xl font-bold tracking-tight text-slate-900">
          Primerjava slovenskih občin
        </h1>
        <p class="mt-1 text-sm text-slate-600 max-w-2xl">
          Pregled ključnih demografskih, finančnih in nabavnih kazalnikov na enem mestu. Vsi podatki so predpomnjeni v lokalni PostgreSQL bazi.
        </p>
      </div>
      <div class="inline-flex items-center gap-2 text-xs text-amber-800 bg-amber-50 border border-amber-200 px-3 py-2 rounded-lg">
        <span class="font-semibold">MVP način:</span>
        <span>vzorčni seed podatki za {{ municipalities.length }} občin (cilj: 212).</span>
      </div>
    </section>

    <!-- Napaka pri nalaganju API-ja -->
    <div
      v-if="error"
      class="rounded-xl border border-rose-200 bg-rose-50 p-4 text-sm text-rose-800 flex items-start justify-between gap-4"
    >
      <div>
        <p class="font-semibold">Povezava z Rust API-jem ni uspela</p>
        <p class="mt-0.5 text-rose-700">
          Preveri, ali tečeta PostgreSQL (<code>docker compose up -d</code>) in backend (<code>cargo run</code>) na naslovu <code>{{ apiBase }}</code>.
        </p>
      </div>
      <button
        type="button"
        class="px-3 py-1.5 rounded-md bg-rose-600 text-white text-xs font-medium hover:bg-rose-700 shrink-0"
        @click="refresh()"
      >
        Poskusi znova
      </button>
    </div>

    <!-- Zbirne KPI kartice -->
    <section class="grid grid-cols-2 lg:grid-cols-4 gap-4">
      <div class="bg-white rounded-xl border border-slate-200 p-4 shadow-sm">
        <div class="text-xs font-medium text-slate-500 uppercase tracking-wide">Občine v bazi</div>
        <div class="mt-2 text-2xl font-bold text-slate-900">{{ municipalities.length }}</div>
        <div class="mt-1 text-xs text-slate-500">Cilj po ETL uvozu: 212</div>
      </div>

      <div class="bg-white rounded-xl border border-slate-200 p-4 shadow-sm">
        <div class="text-xs font-medium text-slate-500 uppercase tracking-wide">Skupaj prebivalcev</div>
        <div class="mt-2 text-2xl font-bold text-slate-900">{{ formatNumber(totalPopulation) }}</div>
        <div class="mt-1 text-xs text-slate-500">SURS (najnovejše leto)</div>
      </div>

      <div class="bg-white rounded-xl border border-slate-200 p-4 shadow-sm">
        <div class="text-xs font-medium text-slate-500 uppercase tracking-wide">Skupna izplačila</div>
        <div class="mt-2 text-2xl font-bold text-emerald-700">{{ formatCompactCurrency(totalPayments) }}</div>
        <div class="mt-1 text-xs text-slate-500">Erar / UJP (zadnje leto)</div>
      </div>

      <div class="bg-white rounded-xl border border-slate-200 p-4 shadow-sm">
        <div class="text-xs font-medium text-slate-500 uppercase tracking-wide">Pogodbe z 1 ponudbo</div>
        <div class="mt-2 text-2xl font-bold text-amber-600">{{ formatPercent(overallSingleBidPct) }}</div>
        <div class="mt-1 text-xs text-slate-500">{{ totalSingleBid }} od {{ totalProcurements }} naročil (eJN)</div>
      </div>
    </section>

    <!-- Interaktivni graf (Bar / Scatter) -->
    <section class="bg-white rounded-xl border border-slate-200 p-5 shadow-sm">
      <div class="flex flex-col lg:flex-row lg:items-center lg:justify-between gap-4 mb-4">
        <div>
          <h2 class="text-lg font-semibold text-slate-900">Vizualna primerjava kazalnikov</h2>
          <p class="text-xs text-slate-500">Klikni stolpec ali piko za podrobnosti izbrane občine.</p>
        </div>

        <div class="flex flex-wrap items-center gap-3">
          <!-- Preklop načina grafa -->
          <div class="inline-flex rounded-lg border border-slate-200 bg-slate-100 p-0.5 text-xs font-medium">
            <button
              type="button"
              class="px-3 py-1.5 rounded-md transition-colors"
              :class="chartMode === 'bar' ? 'bg-white text-slate-900 shadow-sm' : 'text-slate-600 hover:text-slate-900'"
              @click="chartMode = 'bar'"
            >
              Stolpčni graf
            </button>
            <button
              type="button"
              class="px-3 py-1.5 rounded-md transition-colors"
              :class="chartMode === 'scatter' ? 'bg-white text-slate-900 shadow-sm' : 'text-slate-600 hover:text-slate-900'"
              @click="chartMode = 'scatter'"
            >
              Razsevni graf (X / Y)
            </button>
          </div>

          <template v-if="chartMode === 'bar'">
            <select
              v-model="selectedMetric"
              class="text-xs border border-slate-300 rounded-lg px-3 py-1.5 bg-white text-slate-800 focus:outline-none focus:ring-2 focus:ring-emerald-500"
            >
              <option v-for="m in metricOptions" :key="m.key" :value="m.key">
                {{ m.label }}
              </option>
            </select>
          </template>
          <template v-else>
            <label class="flex items-center gap-1.5 text-xs text-slate-600">
              <span>X:</span>
              <select
                v-model="scatterX"
                class="text-xs border border-slate-300 rounded-lg px-2.5 py-1.5 bg-white text-slate-800 focus:outline-none focus:ring-2 focus:ring-emerald-500"
              >
                <option v-for="m in metricOptions" :key="m.key" :value="m.key">
                  {{ m.label }}
                </option>
              </select>
            </label>
            <label class="flex items-center gap-1.5 text-xs text-slate-600">
              <span>Y:</span>
              <select
                v-model="scatterY"
                class="text-xs border border-slate-300 rounded-lg px-2.5 py-1.5 bg-white text-slate-800 focus:outline-none focus:ring-2 focus:ring-emerald-500"
              >
                <option v-for="m in metricOptions" :key="m.key" :value="m.key">
                  {{ m.label }}
                </option>
              </select>
            </label>
          </template>
        </div>
      </div>

      <ClientOnly>
        <EChartBox
          v-if="filteredMunicipalities.length > 0"
          :option="chartOption"
          height="340px"
          @chart-click="onChartClick"
        />
        <div v-else class="h-[340px] flex items-center justify-center text-sm text-slate-400">
          Ni občin za izbrani filter.
        </div>
        <template #fallback>
          <div class="h-[340px] flex items-center justify-center text-sm text-slate-400 bg-slate-50 rounded-lg">
            Nalagam graf...
          </div>
        </template>
      </ClientOnly>
    </section>

    <!-- Tabela občin z iskanjem in sortiranjem -->
    <section class="bg-white rounded-xl border border-slate-200 shadow-sm overflow-hidden">
      <div class="p-4 border-b border-slate-200 flex flex-col sm:flex-row sm:items-center justify-between gap-3">
        <div class="flex flex-wrap items-center gap-3 flex-1">
          <input
            v-model="searchQuery"
            type="text"
            placeholder="Išči po imenu občine, regiji ali šifri..."
            class="w-full sm:w-72 text-sm border border-slate-300 rounded-lg px-3 py-1.5 focus:outline-none focus:ring-2 focus:ring-emerald-500"
          />
          <select
            v-model="selectedRegion"
            class="text-sm border border-slate-300 rounded-lg px-3 py-1.5 bg-white text-slate-800 focus:outline-none focus:ring-2 focus:ring-emerald-500"
          >
            <option value="">Vse regije</option>
            <option v-for="r in regions" :key="r" :value="r">
              {{ r }}
            </option>
          </select>
        </div>
        <div class="text-xs text-slate-500">
          Prikazanih: <strong>{{ sortedMunicipalities.length }}</strong> občin
        </div>
      </div>

      <div class="overflow-x-auto">
        <table class="min-w-full divide-y divide-slate-200 text-sm">
          <thead class="bg-slate-50 text-xs uppercase tracking-wider text-slate-500">
            <tr>
              <th
                v-for="col in columns"
                :key="col.key"
                class="px-4 py-3 font-semibold cursor-pointer hover:text-slate-900 select-none whitespace-nowrap"
                :class="col.align === 'right' ? 'text-right' : 'text-left'"
                @click="toggleSort(col.key)"
              >
                <span>{{ col.label }}</span>
                <span v-if="sortKey === col.key" class="ml-1 text-emerald-600">
                  {{ sortDir === 'asc' ? '▲' : '▼' }}
                </span>
              </th>
              <th class="px-4 py-3 text-right font-semibold whitespace-nowrap">Podrobnosti</th>
            </tr>
          </thead>
          <tbody class="divide-y divide-slate-100 bg-white">
            <tr
              v-for="m in sortedMunicipalities"
              :key="m.id"
              class="hover:bg-emerald-50/40 transition-colors"
            >
              <td class="px-4 py-3 font-medium text-slate-900 whitespace-nowrap">
                <NuxtLink :to="`/obcina/${m.slug}`" class="hover:text-emerald-700 hover:underline">
                  {{ m.name }}
                </NuxtLink>
                <span
                  v-if="m.is_urban"
                  class="ml-2 inline-flex items-center px-1.5 py-0.5 rounded text-[10px] font-medium bg-emerald-50 text-emerald-700 border border-emerald-200"
                >
                  MO
                </span>
              </td>
              <td class="px-4 py-3 text-slate-600 whitespace-nowrap">{{ m.region }}</td>
              <td class="px-4 py-3 text-right tabular-nums whitespace-nowrap">{{ formatNumber(m.population) }}</td>
              <td class="px-4 py-3 text-right tabular-nums whitespace-nowrap">{{ formatNumber(m.avg_age, 1) }}</td>
              <td class="px-4 py-3 text-right tabular-nums whitespace-nowrap">{{ formatCurrency(m.net_income_per_capita) }}</td>
              <td class="px-4 py-3 text-right tabular-nums whitespace-nowrap">{{ formatPercent(m.unemployment_rate) }}</td>
              <td class="px-4 py-3 text-right tabular-nums font-medium text-emerald-700 whitespace-nowrap">
                {{ formatCurrency(m.payments_per_capita) }}
              </td>
              <td class="px-4 py-3 text-right tabular-nums whitespace-nowrap">
                <span
                  v-if="m.single_bid_pct !== null"
                  class="inline-flex items-center px-2 py-0.5 rounded-full text-xs font-medium"
                  :class="m.single_bid_pct >= 30 ? 'bg-amber-100 text-amber-800' : 'bg-slate-100 text-slate-700'"
                >
                  {{ formatPercent(m.single_bid_pct, 0) }} ({{ m.single_bid_count }})
                </span>
                <span v-else class="text-slate-400">–</span>
              </td>
              <td class="px-4 py-3 text-right whitespace-nowrap">
                <NuxtLink
                  :to="`/obcina/${m.slug}`"
                  class="text-xs font-medium text-emerald-700 hover:text-emerald-900"
                >
                  Odpri →
                </NuxtLink>
              </td>
            </tr>
            <tr v-if="!pending && sortedMunicipalities.length === 0">
              <td colspan="9" class="px-4 py-8 text-center text-sm text-slate-500">
                Nobena občina ne ustreza iskalnim kriterijem.
              </td>
            </tr>
          </tbody>
        </table>
      </div>
    </section>
  </div>
</template>

<script setup lang="ts">
import type { EChartsCoreOption } from 'echarts'
import type { MunicipalitiesListResponse, MunicipalitySummary } from '~/types/municipality'
import { formatCompactCurrency, formatCurrency, formatNumber, formatPercent } from '~/utils/format'

type MetricKey =
  | 'net_income_per_capita'
  | 'avg_age'
  | 'payments_per_capita'
  | 'unemployment_rate'
  | 'higher_education_pct'
  | 'foreign_citizens_pct'
  | 'population'
  | 'single_bid_pct'

const config = useRuntimeConfig()
const apiBase = config.public.apiBase

const { data, pending, error, refresh } = await useFetch<MunicipalitiesListResponse>(
  `${apiBase}/municipalities`,
  {
    key: 'municipalities-list',
  },
)

const municipalities = computed<MunicipalitySummary[]>(() => data.value?.items ?? [])

const searchQuery = ref('')
const selectedRegion = ref('')
const sortKey = ref<keyof MunicipalitySummary>('population')
const sortDir = ref<'asc' | 'desc'>('desc')

const chartMode = ref<'bar' | 'scatter'>('bar')
const selectedMetric = ref<MetricKey>('payments_per_capita')
const scatterX = ref<MetricKey>('avg_age')
const scatterY = ref<MetricKey>('net_income_per_capita')

const metricOptions: { key: MetricKey; label: string; unit: string }[] = [
  { key: 'payments_per_capita', label: 'Izplačila na prebivalca (€)', unit: '€' },
  { key: 'net_income_per_capita', label: 'Neto dohodek / preb. (€/leto)', unit: '€' },
  { key: 'avg_age', label: 'Povprečna starost (leta)', unit: 'let' },
  { key: 'population', label: 'Število prebivalcev', unit: '' },
  { key: 'higher_education_pct', label: 'Visokošolska izobrazba (%)', unit: '%' },
  { key: 'foreign_citizens_pct', label: 'Tuji državljani (%)', unit: '%' },
  { key: 'unemployment_rate', label: 'Brezposelnost (%)', unit: '%' },
  { key: 'single_bid_pct', label: 'Delež naročil z 1 ponudbo (%)', unit: '%' },
]

const columns: { key: keyof MunicipalitySummary; label: string; align: 'left' | 'right' }[] = [
  { key: 'name', label: 'Občina', align: 'left' },
  { key: 'region', label: 'Regija', align: 'left' },
  { key: 'population', label: 'Prebivalci', align: 'right' },
  { key: 'avg_age', label: 'Povp. starost', align: 'right' },
  { key: 'net_income_per_capita', label: 'Neto dohodek/preb.', align: 'right' },
  { key: 'unemployment_rate', label: 'Brezposelnost', align: 'right' },
  { key: 'payments_per_capita', label: 'Izplačila/preb.', align: 'right' },
  { key: 'single_bid_pct', label: '1 ponudba', align: 'right' },
]

const regions = computed(() => {
  const set = new Set(municipalities.value.map((m) => m.region))
  return Array.from(set).sort((a, b) => a.localeCompare(b, 'sl'))
})

const filteredMunicipalities = computed(() => {
  const q = searchQuery.value.trim().toLowerCase()
  return municipalities.value.filter((m) => {
    if (selectedRegion.value && m.region !== selectedRegion.value) return false
    if (!q) return true
    return (
      m.name.toLowerCase().includes(q) ||
      m.region.toLowerCase().includes(q) ||
      m.code.toLowerCase().includes(q)
    )
  })
})

const sortedMunicipalities = computed(() => {
  const list = [...filteredMunicipalities.value]
  list.sort((a, b) => {
    const va = a[sortKey.value]
    const vb = b[sortKey.value]
    if (va === null || va === undefined) return 1
    if (vb === null || vb === undefined) return -1
    const cmp =
      typeof va === 'number' && typeof vb === 'number'
        ? va - vb
        : String(va).localeCompare(String(vb), 'sl')
    return sortDir.value === 'asc' ? cmp : -cmp
  })
  return list
})

function toggleSort(key: keyof MunicipalitySummary) {
  if (sortKey.value === key) {
    sortDir.value = sortDir.value === 'asc' ? 'desc' : 'asc'
  } else {
    sortKey.value = key
    sortDir.value = key === 'name' || key === 'region' ? 'asc' : 'desc'
  }
}

const totalPopulation = computed(() =>
  municipalities.value.reduce((acc, m) => acc + (m.population ?? 0), 0),
)
const totalPayments = computed(() =>
  municipalities.value.reduce((acc, m) => acc + (m.total_payments ?? 0), 0),
)
const totalProcurements = computed(() =>
  municipalities.value.reduce((acc, m) => acc + m.procurements_count, 0),
)
const totalSingleBid = computed(() =>
  municipalities.value.reduce((acc, m) => acc + m.single_bid_count, 0),
)
const overallSingleBidPct = computed(() =>
  totalProcurements.value > 0 ? (totalSingleBid.value / totalProcurements.value) * 100 : null,
)

function metricMeta(key: MetricKey) {
  return metricOptions.find((o) => o.key === key) ?? metricOptions[0]
}

const chartOption = computed<EChartsCoreOption>(() => {
  if (chartMode.value === 'bar') {
    const meta = metricMeta(selectedMetric.value)
    const items = [...filteredMunicipalities.value].sort(
      (a, b) => Number(b[selectedMetric.value] ?? 0) - Number(a[selectedMetric.value] ?? 0),
    )
    return {
      tooltip: {
        trigger: 'axis',
        axisPointer: { type: 'shadow' },
        formatter: (params: any) => {
          const p = Array.isArray(params) ? params[0] : params
          return `<strong>${p.name}</strong><br/>${meta.label}: ${formatNumber(p.value, meta.unit === '%' || meta.unit === 'let' ? 1 : 0)} ${meta.unit}`
        },
      },
      grid: { left: 56, right: 24, top: 24, bottom: 48 },
      xAxis: {
        type: 'category',
        data: items.map((m) => m.name),
        axisLabel: { color: '#475569' },
      },
      yAxis: {
        type: 'value',
        axisLabel: { color: '#64748b' },
        splitLine: { lineStyle: { color: '#e2e8f0' } },
      },
      series: [
        {
          name: meta.label,
          type: 'bar',
          barMaxWidth: 54,
          itemStyle: {
            color: '#059669',
            borderRadius: [6, 6, 0, 0],
          },
          data: items.map((m) => ({
            value: m[selectedMetric.value] ?? 0,
            slug: m.slug,
          })),
        },
      ],
    }
  }

  const mx = metricMeta(scatterX.value)
  const my = metricMeta(scatterY.value)

  return {
    tooltip: {
      trigger: 'item',
      formatter: (params: any) => {
        const d = params.data
        return [
          `<strong>${d.name}</strong> (${d.region})`,
          `${mx.label}: ${formatNumber(d.value[0], 1)} ${mx.unit}`,
          `${my.label}: ${formatNumber(d.value[1], 1)} ${my.unit}`,
          `Prebivalcev: ${formatNumber(d.value[2])}`,
        ].join('<br/>')
      },
    },
    grid: { left: 64, right: 32, top: 24, bottom: 52 },
    xAxis: {
      type: 'value',
      name: mx.label,
      nameLocation: 'middle',
      nameGap: 30,
      scale: true,
      splitLine: { lineStyle: { color: '#e2e8f0' } },
    },
    yAxis: {
      type: 'value',
      name: my.label,
      scale: true,
      splitLine: { lineStyle: { color: '#e2e8f0' } },
    },
    series: [
      {
        type: 'scatter',
        symbolSize: (val: number[]) => {
          const pop = val[2] || 20000
          return Math.max(16, Math.min(54, Math.sqrt(pop) / 10))
        },
        itemStyle: {
          color: 'rgba(5, 150, 105, 0.78)',
          borderColor: '#047857',
          borderWidth: 1.5,
        },
        label: {
          show: true,
          formatter: (p: any) => p.data.name,
          position: 'top',
          color: '#334155',
          fontSize: 11,
        },
        data: filteredMunicipalities.value
          .filter((m) => m[scatterX.value] !== null && m[scatterY.value] !== null)
          .map((m) => ({
            name: m.name,
            slug: m.slug,
            region: m.region,
            value: [m[scatterX.value] ?? 0, m[scatterY.value] ?? 0, m.population ?? 0],
          })),
      },
    ],
  }
})

function onChartClick(params: any) {
  const slug = params?.data?.slug
  if (slug) {
    navigateTo(`/obcina/${slug}`)
  }
}
</script>
