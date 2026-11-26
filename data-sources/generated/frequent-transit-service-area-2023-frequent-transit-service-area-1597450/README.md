# Frequent Transit Service Area (2023) — Frequent Transit Service Area

WorldWideView Rust data-source package for `arcgis.159745030bdc.l0`.

ArcGIS FeatureServer layer 'Frequent Transit Service Area' from 'Frequent Transit Service Area (2023)'. Displays the frequent transit service area (FTSA) as defined in SMC 23.84A.038 "T" and implemented in SMC 23.54.015(B).

- ArcGIS item: https://www.arcgis.com/home/item.html?id=159745030bdc4276b0e9f1b20b23b46b
- Service: https://services.arcgis.com/ZOyb2t4B0UYuYNYH/arcgis/rest/services/Frequent_Transit_Service_Area/FeatureServer
- Layer: `Frequent Transit Service Area` (`esriGeometryPolygon`)
- Owner: `SDCI_SeattleCityGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
