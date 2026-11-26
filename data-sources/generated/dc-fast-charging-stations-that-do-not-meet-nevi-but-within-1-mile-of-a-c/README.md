# DC fast charging stations that do not meet NEVI but within 1-mile of a corridor March 2024 — DC

WorldWideView Rust data-source package for `arcgis.4bf092fb5c69.l0`.

ArcGIS FeatureServer layer 'DC_fast_charging_stations_do_not_meet_1mi_requirement_March2024' from 'DC fast charging stations that do not meet NEVI but within 1-mile of a corridor March 2024'. Locations of DC fast charging stations that do not meet NEVI power-level or port count requirements (as of March 2024) but within 1-mile of a corridor. These stations may be upgraded to be NEVI-compliant. Data is from the U.S. Department of Energy's Alternative Fuels Data Center Station Data for Alternative Fuel Corridors (as of March 2024) with an

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4bf092fb5c69474694dced3f3cabe5b0
- Service: https://services3.arcgis.com/bWPjFyq029ChCGur/arcgis/rest/services/DC_fast_charging_stations_do_not_meet_1mi_requirement_March2024/FeatureServer
- Layer: `DC_fast_charging_stations_do_not_meet_1mi_requirement_March2024` (`esriGeometryPoint`)
- Owner: `THoang_CAEnergy`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
