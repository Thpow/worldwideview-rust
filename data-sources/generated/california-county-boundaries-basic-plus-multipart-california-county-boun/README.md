# California County Boundaries - Basic Plus Multipart: California County Boundaries - Basic Plus Multipart

WorldWideView Rust data-source package for `arcgis.8783d3d6c229.l0`.

ArcGIS FeatureServer layer 'California County Boundaries - Basic Plus Multipart' from 'California County Boundaries - Basic Plus Multipart'. *Note: California Department of Fish and Wildlife (CDFW) dissolved the original "County Boundaries - Basic Plus" 19_1 single part dataset to create a multipart dataset instead so that there's only one record per county even if a county has multiple polygons. This feature class is used for cartographic purposes, for generating staistical data, and f

- ArcGIS item: https://www.arcgis.com/home/item.html?id=8783d3d6c2294de49db66d2fea903963
- Service: https://services2.arcgis.com/Uq9r85Potqm3MfRV/arcgis/rest/services/cnty_basicplus_multipart_wm/FeatureServer
- Layer: `California County Boundaries - Basic Plus Multipart` (`esriGeometryPolygon`)
- Owner: `cdfwgis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
