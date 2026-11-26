# California All Public Roads Network — All Roads

WorldWideView Rust data-source package for `arcgis.2d56e65de89c.l0`.

ArcGIS FeatureServer layer 'All Roads' from 'California All Public Roads Network'. The Caltrans All Roads Linear Referencing Services (LRS) dataset provides the base geometry for federally required Highway Performance Monitoring System (HPMS) business data, functionally classified roads for the California Roads System (CRS) (a requirement for federal funding of local agency projects), and the State Highway Network (SHN), which su

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2d56e65de89c418780056651640291e8
- Service: https://caltrans-gis.dot.ca.gov/arcgis/rest/services/CHhighway/All_Roads/FeatureServer
- Layer: `All Roads` (`esriGeometryPolyline`)
- Owner: `California_Department_of_Transportation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
