# Volcanoes Around the World — Sheet1

WorldWideView Rust data-source package for `arcgis.bab2ae2ce18f.l0`.

ArcGIS FeatureServer layer 'Sheet1' from 'Volcanoes Around the World'. This global layer shows volcanoes recorded by the Smithsonian Institution's Volcanoes of the World database (2024). These are volcanoes that have erupted during the Holocene or Pleistocene epochs, which span roughly the last 2.6 million years.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bab2ae2ce18f47e5a41a3522bf1e1399
- Service: https://services7.arcgis.com/iFGeGXTAJXnjq0YN/arcgis/rest/services/Smithsonian_Global_Volcanism_Program_Holocene_Volcano_List_/FeatureServer
- Layer: `Sheet1` (`esriGeometryPoint`)
- Owner: `mm.atlas`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
