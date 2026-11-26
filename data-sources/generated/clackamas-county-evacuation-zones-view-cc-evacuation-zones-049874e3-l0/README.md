# Clackamas County Evacuation Zones View — CC Evacuation Zones

WorldWideView Rust data-source package for `arcgis.049874e39811.l0`.

ArcGIS FeatureServer layer 'CC_Evacuation_Zones' from 'Clackamas County Evacuation Zones View'. Active evacuation zones in Clackamas County.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=049874e398114f05b7a969113143a261
- Service: https://services3.arcgis.com/I2eWXOndpF9m8oKC/arcgis/rest/services/Clackamas_County_Evacuation_Zones_View_New/FeatureServer
- Layer: `CC_Evacuation_Zones` (`esriGeometryPolygon`)
- Owner: `Jon@CCGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
