<template>
  <div ref="chartEl" :style="{ height, width: '100%' }" />
</template>

<script setup lang="ts">
import type { ECharts, EChartsCoreOption } from 'echarts'

const props = withDefaults(
  defineProps<{
    option: EChartsCoreOption
    height?: string
  }>(),
  {
    height: '360px',
  },
)

const emit = defineEmits<{
  (e: 'chart-click', params: any): void
}>()

const chartEl = ref<HTMLElement | null>(null)
let chartInstance: ECharts | null = null
let resizeObserver: ResizeObserver | null = null

onMounted(async () => {
  if (!chartEl.value) return
  const echarts = await import('echarts')
  chartInstance = echarts.init(chartEl.value)
  chartInstance.setOption(props.option, true)
  chartInstance.on('click', (params: any) => {
    emit('chart-click', params)
  })

  resizeObserver = new ResizeObserver(() => {
    chartInstance?.resize()
  })
  resizeObserver.observe(chartEl.value)
})

watch(
  () => props.option,
  (nextOption) => {
    if (chartInstance) {
      chartInstance.setOption(nextOption, true)
    }
  },
  { deep: true },
)

onBeforeUnmount(() => {
  resizeObserver?.disconnect()
  resizeObserver = null
  chartInstance?.dispose()
  chartInstance = null
})
</script>
