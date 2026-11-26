# Garland Weather Stations view — Garland Weather Stations

WorldWideView Rust data-source package for `arcgis.251468ee21ab.l0`.

ArcGIS FeatureServer layer 'Garland_Weather_Stations' from 'Garland Weather Stations_view'. These are weather stations placed in the North, South, Central, East, and West regions of Garland. Contact the Department of Emergency Management for questions.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=251468ee21ab4a0b8e3117d2ec8f1736
- Service: https://services2.arcgis.com/g3rbttPStUJTjAz2/arcgis/rest/services/Garland_Weather_Stations_view/FeatureServer
- Layer: `Garland_Weather_Stations` (`esriGeometryPoint`)
- Owner: `EOC1_garland`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
