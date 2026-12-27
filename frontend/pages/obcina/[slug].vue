<template>
  <div class="space-y-6">
    <!-- Drobtinice -->
    <div class="flex items-center gap-2 text-xs text-slate-500">
      <NuxtLink to="/" class="hover:text-emerald-700 hover:underline">Pregled občin</NuxtLink>
      <span>/</span>
      <span class="text-slate-800 font-medium">{{ detail?.municipality.name || slug }}</span>
    </div>

    <div
      v-if="error"
      class="rounded-xl border border-rose-200 bg-rose-50 p-5 text-sm text-rose-800"
    >
      <p class="font-semibold">Podatkov za občino ni bilo mogoče naložiti.</p>
      <p class="mt-1 text-rose-700">{{ error.message }}</p>
      <NuxtLink to="/" class="inline-block mt-3 text-xs font-medium underline">
        ← Nazaj na pregled občin
      </NuxtLink>
    </div>

    <template v-else-if="detail">
      <!-- Glava občine -->
      <section class="flex flex-col sm:flex-row sm:items-end justify-between gap-4">
        <div>
          <div class="flex items-center gap-2.5">
            <h1 class="text-2xl sm:text-3xl font-bold tracking-tight text-slate-900">
              {{ detail.municipality.name }}
            </h1>
            <span
              v-if="detail.municipality.is_urban"
              class="inline-flex items-center px-2 py-0.5 rounded-full text-xs font-medium bg-emerald-100 text-emerald-800"
            >
              Mestna občina
            </span>
          </div>
          <p class="mt-1 text-sm text-slate-600">
            Regija: <strong>{{ detail.municipality.region }}</strong>
            · Šifra občine: <strong>{{ detail.municipality.code }}</strong>
            <span v-if="detail.municipality.area_km2">
              · Površina: <strong>{{ formatNumber(detail.municipality.area_km2, 1) }} km²</strong>
            </span>
          </p>
        </div>
        <NuxtLink
          to="/"
          class="inline-flex items-center gap-1.5 text-xs font-medium px-3 py-2 rounded-lg bg-white border border-slate-300 text-slate-700 hover:bg-slate-50 self-start sm:self-auto"
        >
          ← Vse občine
        </NuxtLink>
      </section>

      <!-- KPI kartice -->
      <section class="grid grid-cols-2 md:grid-cols-3 lg:grid-cols-6 gap-3">
        <div class="bg-white rounded-xl border border-slate-200 p-4 shadow-sm">
          <div class="text-[11px] font-medium text-slate-500 uppercase">Prebivalci</div>
          <div class="mt-1.5 text-xl font-bold text-slate-900">{{ formatNumber(detail.kpis.population) }}</div>
          <div class="mt-0.5 text-[11px] text-slate-500">SURS</div>
        </div>
        <div class="bg-white rounded-xl border border-slate-200 p-4 shadow-sm">
          <div class="text-[11px] font-medium text-slate-500 uppercase">Povp. starost</div>
          <div class="mt-1.5 text-xl font-bold text-slate-900">{{ formatNumber(detail.kpis.avg_age, 1) }}</div>
          <div class="mt-0.5 text-[11px] text-slate-500">let</div>
        </div>
        <div class="bg-white rounded-xl border border-slate-200 p-4 shadow-sm">
          <div class="text-[11px] font-medium text-slate-500 uppercase">Neto dohodek</div>
          <div class="mt-1.5 text-xl font-bold text-slate-900">{{ formatCurrency(detail.kpis.net_income_per_capita) }}</div>
          <div class="mt-0.5 text-[11px] text-slate-500">na preb. / leto</div>
        </div>
        <div class="bg-white rounded-xl border border-slate-200 p-4 shadow-sm">
          <div class="text-[11px] font-medium text-slate-500 uppercase">Izplačila ({{ detail.kpis.latest_payments_year }})</div>
          <div class="mt-1.5 text-xl font-bold text-emerald-700">{{ formatCompactCurrency(detail.kpis.latest_total_payments) }}</div>
          <div class="mt-0.5 text-[11px] text-slate-500">{{ formatCurrency(detail.kpis.latest_payments_per_capita) }} / preb.</div>
        </div>
        <div class="bg-white rounded-xl border border-slate-200 p-4 shadow-sm">
          <div class="text-[11px] font-medium text-slate-500 uppercase">Javna naročila</div>
          <div class="mt-1.5 text-xl font-bold text-slate-900">{{ detail.kpis.procurements_count }}</div>
          <div class="mt-0.5 text-[11px] text-slate-500">{{ formatCompactCurrency(detail.kpis.total_procurement_value) }}</div>
        </div>
        <div class="bg-white rounded-xl border border-slate-200 p-4 shadow-sm">
          <div class="text-[11px] font-medium text-slate-500 uppercase">1 ponudba (eJN)</div>
          <div class="mt-1.5 text-xl font-bold text-amber-600">{{ formatPercent(detail.kpis.single_bid_pct, 0) }}</div>
          <div class="mt-0.5 text-[11px] text-slate-500">{{ detail.kpis.single_bid_count }} / {{ detail.kpis.awarded_procurements_count }} dodeljenih</div>
        </div>
      </section>

      <!-- Graf izplačil po letih + Zemljevid -->
      <section class="grid grid-cols-1 lg:grid-cols-2 gap-6">
        <div class="bg-white rounded-xl border border-slate-200 p-5 shadow-sm">
          <div class="mb-3">
            <h2 class="text-base font-semibold text-slate-900">Izplačila občine po letih (Erar / UJP)</h2>
            <p class="text-xs text-slate-500">Skupni znesek nakazil (mio €) in število transakcij.</p>
          </div>
          <ClientOnly>
            <EChartBox :option="paymentsChartOption" height="320px" />
            <template #fallback>
              <div class="h-[320px] flex items-center justify-center text-sm text-slate-400 bg-slate-50 rounded-lg">
                Nalagam graf...
              </div>
            </template>
          </ClientOnly>
        </div>

        <div class="bg-white rounded-xl border border-slate-200 p-5 shadow-sm">
          <div class="mb-3">
            <h2 class="text-base font-semibold text-slate-900">Prostorski prikaz občine</h2>
            <p class="text-xs text-slate-500">
              Koordinati: {{ detail.municipality.latitude.toFixed(4) }}° N, {{ detail.municipality.longitude.toFixed(4) }}° E
            </p>
          </div>
          <ClientOnly>
            <MunicipalityMap
              :name="detail.municipality.name"
              :latitude="detail.municipality.latitude"
              :longitude="detail.municipality.longitude"
              :boundary-geojson="detail.municipality.boundary_geojson"
              :area-km2="detail.municipality.area_km2"
              height="320px"
            />
            <template #fallback>
              <div class="h-[320px] flex items-center justify-center text-sm text-slate-400 bg-slate-50 rounded-lg">
                Nalagam zemljevid...
              </div>
            </template>
          </ClientOnly>
        </div>
      </section>

      <!-- Top prejemniki + Demografski trend -->
      <section class="grid grid-cols-1 lg:grid-cols-2 gap-6">
        <div class="bg-white rounded-xl border border-slate-200 shadow-sm overflow-hidden">
          <div class="p-4 border-b border-slate-200 flex items-center justify-between gap-3">
            <div>
              <h2 class="text-base font-semibold text-slate-900">Top prejemniki izplačil</h2>
              <p class="text-xs text-slate-500">Največji prejemniki sredstev občine po letih.</p>
            </div>
            <select
              v-model.number="selectedPaymentYear"
              class="text-xs border border-slate-300 rounded-lg px-2.5 py-1.5 bg-white text-slate-800 focus:outline-none focus:ring-2 focus:ring-emerald-500"
            >
              <option v-for="p in reversedPayments" :key="p.year" :value="p.year">
                Leto {{ p.year }}
              </option>
            </select>
          </div>
          <div class="overflow-x-auto">
            <table class="min-w-full divide-y divide-slate-200 text-sm">
              <thead class="bg-slate-50 text-xs uppercase text-slate-500">
                <tr>
                  <th class="px-4 py-2.5 text-left font-semibold">Prejemnik</th>
                  <th class="px-4 py-2.5 text-left font-semibold">Področje</th>
                  <th class="px-4 py-2.5 text-right font-semibold">Nakazil</th>
                  <th class="px-4 py-2.5 text-right font-semibold">Znesek</th>
                </tr>
              </thead>
              <tbody class="divide-y divide-slate-100">
                <tr v-for="(r, idx) in activeTopRecipients" :key="idx" class="hover:bg-slate-50">
                  <td class="px-4 py-2.5 font-medium text-slate-900">
                    {{ r.name }}
                    <div v-if="r.tax_id" class="text-[11px] text-slate-400">DŠ: {{ r.tax_id }}</div>
                  </td>
                  <td class="px-4 py-2.5 text-xs text-slate-600">{{ r.category || '–' }}</td>
                  <td class="px-4 py-2.5 text-right tabular-nums text-slate-600">{{ formatNumber(r.count) }}</td>
                  <td class="px-4 py-2.5 text-right tabular-nums font-medium text-emerald-700 whitespace-nowrap">
                    {{ formatCompactCurrency(r.amount) }}
                  </td>
                </tr>
              </tbody>
            </table>
          </div>
        </div>

        <div class="bg-white rounded-xl border border-slate-200 shadow-sm overflow-hidden">
          <div class="p-4 border-b border-slate-200">
            <h2 class="text-base font-semibold text-slate-900">Demografija po letih (SURS)</h2>
            <p class="text-xs text-slate-500">Izobrazba, tuji državljani, brezposelnost in dohodki.</p>
          </div>
          <div class="overflow-x-auto">
            <table class="min-w-full divide-y divide-slate-200 text-sm">
              <thead class="bg-slate-50 text-xs uppercase text-slate-500">
                <tr>
                  <th class="px-3 py-2.5 text-left font-semibold">Leto</th>
                  <th class="px-3 py-2.5 text-right font-semibold">Preb.</th>
                  <th class="px-3 py-2.5 text-right font-semibold">Starost</th>
                  <th class="px-3 py-2.5 text-right font-semibold">Izobr.</th>
                  <th class="px-3 py-2.5 text-right font-semibold">Tujci</th>
                  <th class="px-3 py-2.5 text-right font-semibold">Brezp.</th>
                </tr>
              </thead>
              <tbody class="divide-y divide-slate-100">
                <tr v-for="d in reversedDemographics" :key="d.year" class="hover:bg-slate-50">
                  <td class="px-3 py-2.5 font-semibold text-slate-900">{{ d.year }}</td>
                  <td class="px-3 py-2.5 text-right tabular-nums">{{ formatNumber(d.population) }}</td>
                  <td class="px-3 py-2.5 text-right tabular-nums">{{ formatNumber(d.avg_age, 1) }}</td>
                  <td class="px-3 py-2.5 text-right tabular-nums">{{ formatPercent(d.higher_education_pct) }}</td>
                  <td class="px-3 py-2.5 text-right tabular-nums">{{ formatPercent(d.foreign_citizens_pct) }}</td>
                  <td class="px-3 py-2.5 text-right tabular-nums">{{ formatPercent(d.unemployment_rate) }}</td>
                </tr>
              </tbody>
            </table>
          </div>
        </div>
      </section>

      <!-- Zadnja javna naročila -->
      <section class="bg-white rounded-xl border border-slate-200 shadow-sm overflow-hidden">
        <div class="p-4 border-b border-slate-200 flex flex-col sm:flex-row sm:items-center justify-between gap-3">
          <div>
            <h2 class="text-base font-semibold text-slate-900">Zadnja javna naročila (eJN)</h2>
            <p class="text-xs text-slate-500">Naročila z eno samo prejeto ponudbo so posebej označena.</p>
          </div>
          <label class="inline-flex items-center gap-2 text-xs text-slate-700 cursor-pointer select-none">
            <input v-model="onlySingleBid" type="checkbox" class="rounded border-slate-300 text-amber-600 focus:ring-amber-500" />
            <span>Prikaži samo naročila z 1 ponudbo</span>
          </label>
        </div>

        <div class="overflow-x-auto">
          <table class="min-w-full divide-y divide-slate-200 text-sm">
            <thead class="bg-slate-50 text-xs uppercase text-slate-500">
              <tr>
                <th class="px-4 py-3 text-left font-semibold">Objava / eJN</th>
                <th class="px-4 py-3 text-left font-semibold">Predmet naročila</th>
                <th class="px-4 py-3 text-left font-semibold">Izvajalec</th>
                <th class="px-4 py-3 text-right font-semibold">Ocenjena / končna</th>
                <th class="px-4 py-3 text-center font-semibold">Ponudbe</th>
                <th class="px-4 py-3 text-left font-semibold">Status</th>
              </tr>
            </thead>
            <tbody class="divide-y divide-slate-100">
              <tr
                v-for="p in filteredProcurements"
                :key="p.id"
                :class="p.is_single_bid ? 'bg-amber-50/40 hover:bg-amber-50/70' : 'hover:bg-slate-50'"
              >
                <td class="px-4 py-3 whitespace-nowrap text-xs">
                  <div class="font-mono font-medium text-slate-800">{{ p.external_id }}</div>
                  <div class="text-slate-500">{{ formatDate(p.published_date) }}</div>
                </td>
                <td class="px-4 py-3 max-w-md">
                  <div class="font-medium text-slate-900">{{ p.title }}</div>
                  <div class="text-xs text-slate-500 mt-0.5">{{ p.category }} · {{ p.procedure_type }}</div>
                </td>
                <td class="px-4 py-3 text-xs text-slate-700">
                  {{ p.contractor_name || 'V postopku' }}
                </td>
                <td class="px-4 py-3 text-right tabular-nums whitespace-nowrap text-xs">
                  <div v-if="p.final_value" class="font-semibold text-slate-900">{{ formatCurrency(p.final_value) }}</div>
                  <div class="text-slate-500">Ocena: {{ formatCurrency(p.estimated_value) }}</div>
                </td>
                <td class="px-4 py-3 text-center whitespace-nowrap">
                  <span
                    v-if="p.bids_count === 1"
                    class="inline-flex items-center px-2 py-0.5 rounded-full text-xs font-semibold bg-amber-100 text-amber-800 border border-amber-200"
                  >
                    1 ponudba
                  </span>
                  <span
                    v-else-if="p.bids_count !== null"
                    class="inline-flex items-center px-2 py-0.5 rounded-full text-xs font-medium bg-emerald-50 text-emerald-700"
                  >
                    {{ p.bids_count }} ponudb
                  </span>
                  <span v-else class="text-xs text-slate-400">–</span>
                </td>
                <td class="px-4 py-3 whitespace-nowrap text-xs">
                  <span
                    class="inline-flex items-center px-2 py-0.5 rounded text-xs font-medium"
                    :class="p.status === 'awarded' ? 'bg-slate-100 text-slate-700' : 'bg-sky-50 text-sky-700'"
                  >
                    {{ p.status === 'awarded' ? 'Dodeljeno' : p.status === 'published' ? 'Objavljeno' : p.status }}
                  </span>
                </td>
              </tr>
              <tr v-if="filteredProcurements.length === 0">
                <td colspan="6" class="px-4 py-8 text-center text-sm text-slate-500">
                  Ni naročil za izbrani filter.
                </td>
              </tr>
            </tbody>
          </table>
        </div>
      </section>
    </template>
  </div>
</template>

<script setup lang="ts">
import type { EChartsCoreOption } from 'echarts'
import type { MunicipalityDetailResponse } from '~/types/municipality'
import {
  formatCompactCurrency,
  formatCurrency,
  formatDate,
  formatNumber,
  formatPercent,
} from '~/utils/format'

const route = useRoute()
const config = useRuntimeConfig()
const slug = computed(() => String(route.params.slug))

const { data: detail, error } = await useFetch<MunicipalityDetailResponse>(
  () => `${config.public.apiBase}/municipalities/${slug.value}`,
  {
    key: `municipality-${slug.value}`,
  },
)

useHead(() => ({
  title: detail.value
    ? `${detail.value.municipality.name} · si-municipalities`
    : 'si-municipalities',
}))

const reversedPayments = computed(() => [...(detail.value?.payments_history ?? [])].reverse())
const reversedDemographics = computed(() => [...(detail.value?.demographics_history ?? [])].reverse())

const selectedPaymentYear = ref<number | null>(null)
watch(
  reversedPayments,
  (list) => {
    if (list.length > 0 && selectedPaymentYear.value === null) {
      selectedPaymentYear.value = list[0].year
    }
  },
  { immediate: true },
)

const activeTopRecipients = computed(() => {
  const row = detail.value?.payments_history.find((p) => p.year === selectedPaymentYear.value)
  return Array.isArray(row?.top_recipients) ? row!.top_recipients : []
})

const onlySingleBid = ref(false)
const filteredProcurements = computed(() => {
  const list = detail.value?.procurements ?? []
  return onlySingleBid.value ? list.filter((p) => p.is_single_bid) : list
})

const paymentsChartOption = computed<EChartsCoreOption>(() => {
  const history = detail.value?.payments_history ?? []
  return {
    tooltip: {
      trigger: 'axis',
      formatter: (params: any) => {
        const items = Array.isArray(params) ? params : [params]
        const lines = [`<strong>Leto ${items[0]?.name}</strong>`]
        for (const item of items) {
          if (item.seriesName.includes('Znesek')) {
            lines.push(`${item.marker} ${item.seriesName}: ${formatNumber(item.value, 1)} mio €`)
          } else {
            lines.push(`${item.marker} ${item.seriesName}: ${formatNumber(item.value)}`)
          }
        }
        return lines.join('<br/>')
      },
    },
    legend: {
      bottom: 0,
      textStyle: { color: '#475569', fontSize: 12 },
    },
    grid: { left: 52, right: 56, top: 20, bottom: 48 },
    xAxis: {
      type: 'category',
      data: history.map((p) => String(p.year)),
      axisLabel: { color: '#475569' },
    },
    yAxis: [
      {
        type: 'value',
        name: 'mio €',
        axisLabel: { color: '#64748b' },
        splitLine: { lineStyle: { color: '#e2e8f0' } },
      },
      {
        type: 'value',
        name: 'Nakazil',
        axisLabel: { color: '#64748b' },
        splitLine: { show: false },
      },
    ],
    series: [
      {
        name: 'Znesek izplačil (mio €)',
        type: 'bar',
        barMaxWidth: 48,
        itemStyle: { color: '#059669', borderRadius: [6, 6, 0, 0] },
        data: history.map((p) => Number((p.total_amount / 1_000_000).toFixed(2))),
      },
      {
        name: 'Št. nakazil',
        type: 'line',
        yAxisIndex: 1,
        smooth: true,
        symbolSize: 8,
        itemStyle: { color: '#0284c7' },
        lineStyle: { width: 2.5, color: '#0284c7' },
        data: history.map((p) => p.payment_count),
      },
    ],
  }
})
</script>
