# FWS National Realty Approved Acquisition Boundaries — FWSApproved

WorldWideView Rust data-source package for `arcgis.dae48a3dcd65.l0`.

ArcGIS FeatureServer layer 'FWSApproved' from 'FWS National Realty Approved Acquisition Boundaries'. The intended application of this data layer is as a cadastral framework for use with other data layers in GIS and mapping applications. It is specifically not intended to be used as a land survey or representation of land for conveyance or tax purposes.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dae48a3dcd654e7ea09d386cae052eab
- Service: https://services.arcgis.com/QVENGdaPbd4LUkLV/arcgis/rest/services/FWSApproved_Authoritative/FeatureServer
- Layer: `FWSApproved` (`esriGeometryPolygon`)
- Owner: `paul_hoeffler@fws.gov_fws`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
