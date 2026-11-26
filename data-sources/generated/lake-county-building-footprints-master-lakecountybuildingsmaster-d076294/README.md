# Lake County Building Footprints Master — Lake County Buildings Master

WorldWideView Rust data-source package for `arcgis.d0762940880f.l0`.

ArcGIS FeatureServer layer 'LakeCountyBuildingsMaster' from 'Lake County Building Footprints Master'. Master building footprint layer for Lake County, Colorado. Updated continuously based on satellite imagery. Not survey grade or an exhaustive list of features.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d0762940880f40689cfa2e5a11b296c4
- Service: https://services1.arcgis.com/38PTfoP8IjlBsxZN/arcgis/rest/services/LakeCountyBuildingFootprints_Master/FeatureServer
- Layer: `LakeCountyBuildingsMaster` (`esriGeometryPolygon`)
- Owner: `Appraiser2018`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
