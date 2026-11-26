# Soil Moisture (Anthony.MDC)

WorldWideView Rust data-source package for `arcgis.4fa70f9832e4.l0`.

ArcGIS FeatureServer layer 'Soil Moisture' from 'Soil Moisture'. Point feature class of WWTP Soil Moisture monitoring points.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4fa70f9832e4422391672b48b957ed9b
- Service: https://services9.arcgis.com/CzWZ8m5FuciqBibe/arcgis/rest/services/Soil_Moisture/FeatureServer
- Layer: `Soil Moisture` (`esriGeometryPoint`)
- Owner: `Anthony.MDC`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
