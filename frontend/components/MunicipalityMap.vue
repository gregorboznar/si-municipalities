<template>
  <div class="relative w-full rounded-lg overflow-hidden border border-slate-200 bg-slate-100" :style="{ height }">
    <div ref="mapEl" class="w-full h-full z-10" />
    <div class="absolute bottom-2 left-2 z-20 bg-white/90 backdrop-blur-sm text-[11px] text-slate-600 px-2.5 py-1 rounded border border-slate-200 shadow-sm">
      Poenostavljen MVP obris · Pripravljeno za GURS / eProstor GeoJSON &amp; PostGIS
    </div>
  </div>
</template>

<script setup lang="ts">
import type { Map as LeafletMap } from 'leaflet'

const props = withDefaults(
  defineProps<{
    name: string
    latitude: number
    longitude: number
    boundaryGeojson?: Record<string, any> | null
    areaKm2?: number | null
    height?: string
  }>(),
  {
    boundaryGeojson: null,
    areaKm2: null,
    height: '360px',
  },
)

const mapEl = ref<HTMLElement | null>(null)
let mapInstance: LeafletMap | null = null

async function renderMap() {
  if (!mapEl.value) return
  const L = await import('leaflet')

  if (mapInstance) {
    mapInstance.remove()
    mapInstance = null
  }

  mapInstance = L.map(mapEl.value, {
    scrollWheelZoom: false,
  }).setView([props.latitude, props.longitude], 11)

  L.tileLayer('https://{s}.tile.openstreetmap.org/{z}/{x}/{y}.png', {
    attribution: '&copy; OpenStreetMap',
    maxZoom: 18,
  }).addTo(mapInstance)

  const popupText = props.areaKm2
    ? `<strong>${props.name}</strong><br/>Površina: ${props.areaKm2} km²`
    : `<strong>${props.name}</strong>`

  L.circleMarker([props.latitude, props.longitude], {
    radius: 6,
    fillColor: '#059669',
    color: '#ffffff',
    weight: 2,
    fillOpacity: 1,
  })
    .addTo(mapInstance)
    .bindPopup(popupText)

  if (props.boundaryGeojson) {
    const geoLayer = L.geoJSON(props.boundaryGeojson as any, {
      style: {
        color: '#059669',
        weight: 2,
        fillColor: '#10b981',
        fillOpacity: 0.18,
      },
    }).addTo(mapInstance)

    geoLayer.bindPopup(popupText)
    const bounds = geoLayer.getBounds()
    if (bounds.isValid()) {
      mapInstance.fitBounds(bounds, { padding: [24, 24] })
    }
  }
}

onMounted(() => {
  renderMap()
})

watch(
  () => [props.latitude, props.longitude, props.boundaryGeojson],
  () => {
    renderMap()
  },
)

onBeforeUnmount(() => {
  if (mapInstance) {
    mapInstance.remove()
    mapInstance = null
  }
})
</script>
