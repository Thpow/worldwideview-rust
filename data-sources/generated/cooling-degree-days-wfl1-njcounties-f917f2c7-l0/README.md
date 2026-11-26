# Cooling Degree Days — NJCounties

WorldWideView Rust data-source package for `arcgis.f917f2c774de.l0`.

ArcGIS FeatureServer layer 'NJCounties' from 'Cooling Degree Days_WFL1'. The number of cooling degree days per year reflects the amount of energy people use to cool buildings during the warm season. For example, many people like to keep indoor temperatures at 65°F. On a day when the average outdoor temperature is 85°F, reducing the indoor temperature by 20 degrees over 1 day requires 20 degrees of cooling multiplied by 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f917f2c774de487f871278b69343e437
- Service: https://services1.arcgis.com/ze0XBzU1FXj94DJq/arcgis/rest/services/Cooling_Degree_Days_WFL1/FeatureServer
- Layer: `NJCounties` (`esriGeometryPolygon`)
- Owner: `ljmarxen_rutgers`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
