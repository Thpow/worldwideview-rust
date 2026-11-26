# Tributary Areas — WWRF Tributary Area

WorldWideView Rust data-source package for `arcgis.58be69747f42.l0`.

ArcGIS FeatureServer layer 'WWRFTributaryArea' from 'TributaryAreas'. Tributary areas of the Los Angeles County Sanitation Districts' wastewater treatment plants.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=58be69747f424394a09ea9fa8333559d
- Service: https://services6.arcgis.com/mfr5GsRh8UYwsJgO/arcgis/rest/services/TributaryAreas/FeatureServer
- Layer: `WWRFTributaryArea` (`esriGeometryPolygon`)
- Owner: `nathanheick@lacsd.org`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
