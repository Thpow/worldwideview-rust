# Apartment Market Vacancy by Census Tract — Vacancy

WorldWideView Rust data-source package for `arcgis.51f542fa322a.l0`.

ArcGIS FeatureServer layer 'Vacancy' from 'Apartment Market Vacancy by Census Tract'. Displacement risk indicator classifying community reporting areas according to apartment vacancy.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=51f542fa322a49289ec193750f0c22d6
- Service: https://services.arcgis.com/ZOyb2t4B0UYuYNYH/arcgis/rest/services/Vacancy/FeatureServer
- Layer: `Vacancy` (`esriGeometryPolygon`)
- Owner: `Planning_SeattleCityGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
