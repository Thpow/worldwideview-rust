# Recreation Water Quality Database — Monitoring Stations

WorldWideView Rust data-source package for `arcgis.b060340b2cd6.l0`.

ArcGIS FeatureServer layer 'Monitoring_Stations' from 'Recreation Water Quality Database'. PUBLIC VIEW OF -Recreational Water Quality database used to store, update, and publicize data. Connects to Survey123s, GeoMean Calculator tool, and public map

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b060340b2cd64298ab663d637227ad4c
- Service: https://services2.arcgis.com/kCu40SDxsCGcuUWO/arcgis/rest/services/PUBLICVIEWRecreationWaterQualityDatabase/FeatureServer
- Layer: `Monitoring_Stations` (`esriGeometryPoint`)
- Owner: `ecmason_admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
