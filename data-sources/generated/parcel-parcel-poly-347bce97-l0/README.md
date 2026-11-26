# Parcel — Parcel poly

WorldWideView Rust data-source package for `arcgis.347bce97227c.l0`.

ArcGIS FeatureServer layer 'Parcel_poly' from 'Parcel'. A polygon feature class of the property ownership boundaries as defined by legal description and deeds.┬аUsed for Maintaining property boundaries throughout Miami-Dade County.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=347bce97227c4b54b04a3e626b558950
- Service: https://services.arcgis.com/8Pc9XBTAsYuxx9Ny/arcgis/rest/services/Parcelpoly_gdb/FeatureServer
- Layer: `Parcel_poly` (`esriGeometryPolygon`)
- Owner: `MDPublisher`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
