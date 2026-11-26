# Warming Centers Public View — Warming Stations

WorldWideView Rust data-source package for `arcgis.685e9e3c00a5.l0`.

ArcGIS FeatureServer layer 'WarmingStations' from 'Warming Centers Public View'. Read-only view of warming centers in Columbus, Ohio; used in publicly shared Find Nearest Warming Centers web application

- ArcGIS item: https://www.arcgis.com/home/item.html?id=685e9e3c00a54d9fbb5cb557f492d921
- Service: https://services1.arcgis.com/9yy6msODkIBzkUXU/arcgis/rest/services/Warming_Stations_Staging_Public_View_2/FeatureServer
- Layer: `WarmingStations` (`esriGeometryPoint`)
- Owner: `ColumbusOhioGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
