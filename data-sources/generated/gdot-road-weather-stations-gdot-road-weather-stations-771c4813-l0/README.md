# GDOT Road Weather Stations

WorldWideView Rust data-source package for `arcgis.771c48134a9c.l0`.

ArcGIS FeatureServer layer 'GDOT_Road_Weather_Stations' from 'GDOT Road Weather Stations'. GDOT Road Weather Stations are updated every 30 minutes from NWS.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=771c48134a9c480eaab68d525bfa380c
- Service: https://services1.arcgis.com/2iUE8l8JKrP2tygQ/arcgis/rest/services/GDOT_Road_Weather_Stations/FeatureServer
- Layer: `GDOT_Road_Weather_Stations` (`esriGeometryPoint`)
- Owner: `rbagby_gema`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
