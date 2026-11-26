# World Airports: World_Airports

WorldWideView Rust data-source package for `arcgis.e90996158f0a.l0`.

ArcGIS FeatureServer layer 'World_Airports' from 'World Airports'. Airports of the world from OurAirports. Stand: October 2026

- ArcGIS item: https://www.arcgis.com/home/item.html?id=e90996158f0a464189098881379597a6
- Service: https://services2.arcgis.com/jUpNdisbWqRpMo35/arcgis/rest/services/Airports28062017/FeatureServer
- Layer: `World_Airports` (`esriGeometryPoint`)
- Owner: `esri_DE_content`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
