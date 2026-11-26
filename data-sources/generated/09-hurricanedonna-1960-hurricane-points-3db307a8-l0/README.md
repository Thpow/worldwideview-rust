# 09 Hurricane Donna 1960 — Hurricane Points

WorldWideView Rust data-source package for `arcgis.3db307a8e740.l0`.

ArcGIS FeatureServer layer 'Hurricane Points' from '09_HurricaneDonna_1960'. Hurricane Donna struck the Florida Keys as a Category 4 Hurricane and then up the east coast causing $900 Million in damgages and 364 fatalities.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=3db307a8e74040a6b5c18f8e371d7ad6
- Service: https://services.arcgis.com/nzS0F0zdNLvs7nc8/arcgis/rest/services/09_HurricaneDonna_1960/FeatureServer
- Layer: `Hurricane Points` (`esriGeometryPoint`)
- Owner: `StoryMaps`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
