# Mo Go Stations

WorldWideView Rust data-source package for `arcgis.aed58cd4930d.l0`.

ArcGIS FeatureServer layer 'MoGo Stations' from 'MoGoStations'. Locations of MoGo Bike Share pickup / drop-off stations, as of August of 2017. These are the initial locations put in place at launch. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=aed58cd4930d44db9da8867c5e784efd
- Service: https://services6.arcgis.com/kpe5MwFGvZu9ezGW/arcgis/rest/services/MoGoStations/FeatureServer
- Layer: `MoGo Stations` (`esriGeometryPoint`)
- Owner: `JLongDDP`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
