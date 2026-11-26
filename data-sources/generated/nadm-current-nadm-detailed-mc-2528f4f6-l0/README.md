# NADM Current — nadm detailed MC

WorldWideView Rust data-source package for `arcgis.2528f4f6b321.l0`.

ArcGIS FeatureServer layer 'nadm_detailed_MC' from 'NADM Current'. The North American Drought Monitor (NADM) is a cooperative effort between drought experts in Canada, Mexico and the United States to monitor drought across the continent on an ongoing basis. ... 2002) has been extremely successful in assessing and communicating the state of drought in the US on a weekly basis.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2528f4f6b3214851a02549cef730726a
- Service: https://services5.arcgis.com/0OTVzJS4K09zlixn/arcgis/rest/services/NADM_Current/FeatureServer
- Layer: `nadm_detailed_MC` (`esriGeometryPolygon`)
- Owner: `cpoulsen2`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
