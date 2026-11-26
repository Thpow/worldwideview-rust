# Vann

WorldWideView Rust data-source package for `arcgis.914d32f7832c.l1`.

ArcGIS FeatureServer layer 'Vann' from 'Temperature Increase from 2009_2050 That Would Impact Viking Sites in Norway_WFL1'. Permafrost coverage in Norway and projected land temperature changes from 2009 to 2050 in relation to Archaeological Viking Sites.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=914d32f7832c41d1bd68cffdbfa58f35
- Service: https://services7.arcgis.com/wRItayjSgRt5HTj5/arcgis/rest/services/Temperature_Increase_from_2009_2050_That_Would_Impact_Viking_Sites_in_Norway_WFL1/FeatureServer
- Layer: `Vann` (`esriGeometryPolygon`)
- Owner: `emily.farmer@live.longwood.edu_longwood`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
