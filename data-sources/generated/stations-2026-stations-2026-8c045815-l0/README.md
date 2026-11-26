# stations 2026

WorldWideView Rust data-source package for `arcgis.8c045815b922.l0`.

ArcGIS FeatureServer layer 'stations_2026' from 'stations_2026'. This data displays soil moisture stations by network across the United States.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8c045815b922496abd8011b8f0dae5bc
- Service: https://services2.arcgis.com/C8EMgrsFcRFL6LrL/arcgis/rest/services/stations_2026/FeatureServer
- Layer: `stations_2026` (`esriGeometryPoint`)
- Owner: `Rocky.Bilotta_noaa`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
