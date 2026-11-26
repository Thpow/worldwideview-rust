# British Columbia Water Scarcity Levels — B.C. Water Scarcity

WorldWideView Rust data-source package for `arcgis.d05636f90157.l0`.

ArcGIS FeatureServer layer 'B.C. Water Scarcity' from 'British Columbia Water Scarcity Levels'. The B.C. Water Scarcity Level Layer represents the current water scarcity levels in British Columbia. This layer is currently a pilot project. Water scarcity levels describe the risk of water shortage for people or ecosystems, reflecting local watershed values and indicators.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d05636f901574eb1b508aa39513f5ce8
- Service: https://services1.arcgis.com/xeMpV7tU1t4KD3Ei/arcgis/rest/services/British_Columbia_Water_Scarcity_Levels_(view)/FeatureServer
- Layer: `B.C. Water Scarcity` (`esriGeometryPolygon`)
- Owner: `EM.RegionalDrought`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
