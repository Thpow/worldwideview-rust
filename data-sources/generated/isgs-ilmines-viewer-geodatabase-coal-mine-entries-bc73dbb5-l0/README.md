# ISGS Ilmines Viewer Geodatabase — Coal Mine Entries

WorldWideView Rust data-source package for `arcgis.bc73dbb5361f.l0`.

ArcGIS FeatureServer layer 'Coal Mine Entries' from 'ISGS  ILMINES Viewer Geodatabase'. The Coal Mines in Illinois Viewer Geodatabase contains all the data to construct the Coal Mine Viewer (ILMines) App.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bc73dbb5361f457f8bb68508988b7a69
- Service: https://services9.arcgis.com/9NSsJKjbseNHCAQD/arcgis/rest/services/ISGS__ILMINES_04_01_2023_WFL1/FeatureServer
- Layer: `Coal Mine Entries` (`esriGeometryPoint`)
- Owner: `amyers76_PRI`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
