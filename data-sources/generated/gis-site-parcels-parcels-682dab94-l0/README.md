# GIS Site Parcels: Parcels

WorldWideView Rust data-source package for `arcgis.682dab943f0e.l0`.

ArcGIS FeatureServer layer 'Parcels' from 'GIS Site Parcels'. Lake County parcel data to be used with parcel viewer site.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=682dab943f0e4a1d91870a162b152827
- Service: https://services5.arcgis.com/8CXRnvSfSpwdf0R6/arcgis/rest/services/GIS_Site_Parcels/FeatureServer
- Layer: `Parcels` (`esriGeometryPolygon`)
- Owner: `lakecountyod`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
