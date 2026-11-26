# LRS Routes with Measures TDA — basemap route road

WorldWideView Rust data-source package for `arcgis.4309e1b55bcd.l0`.

ArcGIS FeatureServer layer 'basemap_route_road' from 'LRS_Routes_with_Measures_TDA'. The LRS Routes with Measures feature class feature is a weekly snapshot of the FDOT linear referencing system (LRS). It is a geometric representation of the roadways in RCI. It contains measure values (polyline-M) that are used to support event mapping of features and characteristics from FDOT's Roadway Characteristics Inventory (RCI) and Traffic C

- ArcGIS item: https://www.arcgis.com/home/item.html?id=4309e1b55bcd4cc39c4bad8a9bd5a9a3
- Service: https://services1.arcgis.com/O1JpcwDW8sjYuddV/arcgis/rest/services/LRS_Routes_with_Measures_TDA/FeatureServer
- Layer: `basemap_route_road` (`esriGeometryPolyline`)
- Owner: `mark.welsh_fdot9`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
