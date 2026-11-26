# Smith River Observation Stations — Gasquet Weather Station

WorldWideView Rust data-source package for `arcgis.2ee993698ab9.l0`.

ArcGIS FeatureServer layer 'Gasquet Weather Station' from 'Smith River Observation Stations_WFL1'. Precipitation gauges, stream gauges, and weather stations in the Smith River watershed. Information gathered from NOAA and CDEC.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2ee993698ab94b4f8d4d52f1c6352309
- Service: https://services5.arcgis.com/wXYNaciObHUosEnt/arcgis/rest/services/Smith_River_Observation_Stations_WFL1/FeatureServer
- Layer: `Gasquet Weather Station` (`esriGeometryPoint`)
- Owner: `mriddle01`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
