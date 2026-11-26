# Urban Heat Islands in Michigan — S1 data CSV XLSX MI Jtracts

WorldWideView Rust data-source package for `arcgis.def96ec65c82.l0`.

ArcGIS FeatureServer layer 'S1_data_CSV_XLSX_MI_JTRACTS' from 'Urban Heat Islands in Michigan'. This feature layer contains the Urban Heat Islands showing urbanized areas in Michigan that experience higher temperatures than outlying areas. This data shows the daytime temperature difference between urban and rural areas in degrees Celsius based on Michigan 2010 Census tracts.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=def96ec65c824bc2bc9e1b38d3861bec
- Service: https://services1.arcgis.com/FNjlrOFR0aGJ71Tg/arcgis/rest/services/Urban_Heat_Island/FeatureServer
- Layer: `S1_data_CSV_XLSX_MI_JTRACTS` (`esriGeometryPolygon`)
- Owner: `EgleAdmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
