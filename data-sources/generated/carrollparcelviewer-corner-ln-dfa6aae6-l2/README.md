# Carroll Parcel Viewer — Corner LN

WorldWideView Rust data-source package for `arcgis.dfa6aae6ed0f.l2`.

ArcGIS FeatureServer layer 'CORNER_LN' from 'CarrollParcelViewer'. Carroll County Parcel viewer

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dfa6aae6ed0f47458145638cba67c9e8
- Service: https://services2.arcgis.com/kQPfxbSKhIDcSFXL/arcgis/rest/services/CarrollParcelViewer/FeatureServer
- Layer: `CORNER_LN` (`esriGeometryPolyline`)
- Owner: `GTPDD`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
