# (EGP) USA Wilderness — Non-Federal Lands within Wilderness

WorldWideView Rust data-source package for `arcgis.cdd2f29f2d45.l1`.

ArcGIS FeatureServer layer 'Non-Federal Lands within Wilderness' from '(EGP) USA Wilderness'. This layer shows all wilderness areas and non-federal lands within wilderness areas in the United States, categorized by ownership. The National Wilderness Preservation System includes wilderness areas in the United States designated by the Wilderness Act of 1964 and all subsequent wilderness laws. Today, more than 800 wilderness areas exist in 44 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cdd2f29f2d454b5ba434806597b616ad
- Service: https://services1.arcgis.com/ERdCHt0sNM6dENSD/arcgis/rest/services/Wilderness_Areas_in_the_United_States/FeatureServer
- Layer: `Non-Federal Lands within Wilderness` (`esriGeometryPolygon`)
- Owner: `egp_admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
