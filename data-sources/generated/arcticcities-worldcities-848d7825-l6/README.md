# Arctic Cities — WorldCities (david.w.grover)

WorldWideView Rust data-source package for `arcgis.848d7825815b.l6`.

ArcGIS FeatureServer layer 'WorldCities' from 'ArcticCities'. Arctic Cities

- ArcGIS item: https://www.arcgis.com/home/item.html?id=848d7825815b413f9f3a3ee22b26a734
- Service: https://services.arcgis.com/jIL9msH9OI208GCb/arcgis/rest/services/ArcticCities/FeatureServer
- Layer: `WorldCities` (`esriGeometryPoint`)
- Owner: `david.w.grover`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
