# CityVeniceZoning: CityVeniceZoning

WorldWideView Rust data-source package for `arcgis.bd63715a0596.l0`.

ArcGIS FeatureServer layer 'CityVeniceZoning' from 'CityVeniceZoning'. The City Venice Zoning layer contains zoning designation polys for the City of Venice.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bd63715a059642eabc035515d2e66fa7
- Service: https://ags3.scgov.net/server/rest/services/Hosted/CityVeniceZoning/FeatureServer
- Layer: `CityVeniceZoning` (`esriGeometryPolygon`)
- Owner: `dcoley_sarco`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
