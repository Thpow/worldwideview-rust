# part 1 green data center — Chosen Site

WorldWideView Rust data-source package for `arcgis.c66146d0d2c1.l0`.

ArcGIS FeatureServer layer 'Chosen Site' from 'part 1_ green data center web map_WFL1'. Chosen site for Green Data Center. The location is I-90 W, Verona, NY, 13478. The acreage is approximately 190 acres and the annual expected solar radiation is 4.216 watt/m^2

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c66146d0d2c142a7b011ad6e02e5df2b
- Service: https://services2.arcgis.com/LNyGjxxQBXWW0vo0/arcgis/rest/services/part_1__green_data_center_web_map_WFL1/FeatureServer
- Layer: `Chosen Site` (`esriGeometryPolygon`)
- Owner: `moejones_CU`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
