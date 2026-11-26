# Ocean Intrusion 5 — Continents WM

WorldWideView Rust data-source package for `arcgis.e0affd9ecd13.l0`.

ArcGIS FeatureServer layer 'Continents_WM' from 'Ocean Intrusion 5_WFL1'. Inundation of land by rising sea level of up to5 meters

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e0affd9ecd134fda86645c50a4f3b4ad
- Service: https://services.arcgis.com/6DIQcwlPy8knb6sg/arcgis/rest/services/Ocean_Intrusion_5_WFL1/FeatureServer
- Layer: `Continents_WM` (`esriGeometryPolyline`)
- Owner: `Witek`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
