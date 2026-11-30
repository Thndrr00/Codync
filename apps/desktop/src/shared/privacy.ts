export interface PrivacyDataMap {
  policyUrl: string
  entries: PrivacyDataEntry[]
}
export interface PrivacyDataEntry {
  id: string
  title: string
  location: string
  retention: string
  egress: string
  manageUrl: string
}
