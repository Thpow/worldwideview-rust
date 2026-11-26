# Trail Conditions MBS — MBSTrails

WorldWideView Rust data-source package for `arcgis.aa7469573d1c.l0`.

ArcGIS FeatureServer layer 'MBSTrails' from 'TrailConditionsMBS'. Trails on the Mt. Baker-Snoqualmie National Forest to help inform the public about current trail conditions.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=aa7469573d1c4a6280adffca67cf53fa
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/TrailConditionsMBS/FeatureServer
- Layer: `MBSTrails` (`esriGeometryPolyline`)
- Owner: `USFSRegion06`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
