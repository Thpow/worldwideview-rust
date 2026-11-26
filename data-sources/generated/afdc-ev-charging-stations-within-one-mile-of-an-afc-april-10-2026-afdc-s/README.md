# AFDC EV Charging Stations within one mile of an AFC (April 10 2026) — AFDC Stations NEVI

WorldWideView Rust data-source package for `arcgis.bdcc2b831fac.l0`.

ArcGIS FeatureServer layer 'AFDC_Stations_NEVI' from 'AFDC EV Charging Stations within one mile of an AFC (April 10 2026)'. Locations of EV charging stations within one mile of an Alternative Fuel Corridor. Data is from the U.S. Department of Energy's Alternative Fuels Data Center Station Data for Alternative Fuel Corridors (as of March 2026) with analysis from the California Energy Commission.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bdcc2b831fac4465b176d4d223fae5ce
- Service: https://services3.arcgis.com/bWPjFyq029ChCGur/arcgis/rest/services/AFDC_Stations_NEVI/FeatureServer
- Layer: `AFDC_Stations_NEVI` (`esriGeometryPoint`)
- Owner: `dichien_CAEnergy`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
