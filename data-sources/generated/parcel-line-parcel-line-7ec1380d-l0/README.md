# Parcel Line

WorldWideView Rust data-source package for `arcgis.7ec1380de342.l0`.

ArcGIS FeatureServer layer 'Parcel_line' from 'Parcel Line'. A line feature class of the parcel lines conforming the boundaries of the parcel polygons feature class.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7ec1380de3424fc89e172913df1ccb58
- Service: https://services.arcgis.com/8Pc9XBTAsYuxx9Ny/arcgis/rest/services/Parcelline_gdb/FeatureServer
- Layer: `Parcel_line` (`esriGeometryPolyline`)
- Owner: `MDPublisher`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
