# Breathe (Guaranteed Income) Eligible Tracts — gbi eligible tracts

WorldWideView Rust data-source package for `arcgis.bfe05a6031dc.l0`.

ArcGIS FeatureServer layer 'gbi_eligible_tracts' from 'Breathe (Guaranteed Income) Eligible Tracts'. Breathe – LA County’s Guaranteed Income Program: Eligible census tracts based on tract median income and COVID need tier **This layer depreciated as geographic eligibility is now based solely on AMI, not COVID need tier**

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bfe05a6031dc4251bdd039f15e457cb0
- Service: https://services.arcgis.com/RmCCgQtiZLDCtblq/arcgis/rest/services/GBI_Eligible_Tracts/FeatureServer
- Layer: `gbi_eligible_tracts` (`esriGeometryPolygon`)
- Owner: `SJulius@isd.lacounty.gov_lacounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
