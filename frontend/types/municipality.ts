export interface MunicipalitySummary {
  id: number
  code: string
  slug: string
  name: string
  region: string
  is_urban: boolean
  area_km2: number | null
  latitude: number
  longitude: number
  demo_year: number | null
  population: number | null
  avg_age: number | null
  net_income_per_capita: number | null
  higher_education_pct: number | null
  foreign_citizens_pct: number | null
  unemployment_rate: number | null
  payments_year: number | null
  total_payments: number | null
  payment_count: number | null
  payments_per_capita: number | null
  procurements_count: number
  single_bid_count: number
  single_bid_pct: number | null
}

export interface MunicipalitiesListResponse {
  count: number
  items: MunicipalitySummary[]
}

export interface MunicipalityRecord {
  id: number
  code: string
  slug: string
  name: string
  region: string
  is_urban: boolean
  area_km2: number | null
  latitude: number
  longitude: number
  boundary_geojson: Record<string, any> | null
  updated_at: string
}

export interface DemographicsRecord {
  id: number
  year: number
  population: number
  avg_age: number
  net_income_per_capita: number
  higher_education_pct: number
  foreign_citizens_pct: number
  unemployment_rate: number | null
  source: string
}

export interface TopRecipient {
  name: string
  tax_id?: string | null
  amount: number
  count: number
  category?: string | null
}

export interface PaymentYearRecord {
  id: number
  year: number
  total_amount: number
  payment_count: number
  top_recipients: TopRecipient[]
  source: string
}

export interface PublicProcurementRecord {
  id: number
  external_id: string
  title: string
  category: string
  procedure_type: string
  estimated_value: number | null
  final_value: number | null
  bids_count: number | null
  is_single_bid: boolean | null
  contractor_name: string | null
  published_date: string
  awarded_date: string | null
  status: string
  source_url: string | null
  source: string
}

export interface MunicipalityKpis {
  population: number | null
  avg_age: number | null
  net_income_per_capita: number | null
  higher_education_pct: number | null
  foreign_citizens_pct: number | null
  unemployment_rate: number | null
  latest_payments_year: number | null
  latest_total_payments: number | null
  latest_payments_per_capita: number | null
  latest_payment_count: number | null
  procurements_count: number
  awarded_procurements_count: number
  single_bid_count: number
  single_bid_pct: number | null
  total_procurement_value: number
}

export interface MunicipalityDetailResponse {
  municipality: MunicipalityRecord
  kpis: MunicipalityKpis
  demographics_history: DemographicsRecord[]
  payments_history: PaymentYearRecord[]
  procurements: PublicProcurementRecord[]
}
