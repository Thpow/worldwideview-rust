# EV Charging Stations (Giscob)

WorldWideView Rust data-source package for `arcgis.1a3579c18d44.l2`.

ArcGIS FeatureServer layer 'EV_CHARGING_STATIONS' from 'EV Charging Stations'. Point feature representing locations of Electric Vehicle Charging Stations in downtown Burlington

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1a3579c18d444601b6ac316cca625d41
- Service: https://services1.arcgis.com/xbWF6o8qyXoMFa8L/arcgis/rest/services/EV_CHARGING_STATIONS/FeatureServer
- Layer: `EV_CHARGING_STATIONS` (`esriGeometryPoint`)
- Owner: `GISCOB`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
