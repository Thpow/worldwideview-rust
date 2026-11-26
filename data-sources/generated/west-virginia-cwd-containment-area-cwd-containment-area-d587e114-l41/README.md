# West Virginia CWD Containment Area

WorldWideView Rust data-source package for `arcgis.d587e1147779.l41`.

ArcGIS FeatureServer layer 'CWD Containment Area' from 'West Virginia CWD Containment Area'. The WVDNR CWD Containment Area includes all of Berkeley, Grant, Hampshire, Hardy, Jefferson, Mineral, Morgan, and Pendleton Counties.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d587e11477794599873ad533be8dace5
- Service: https://services9.arcgis.com/SQbkdxLkuQJuLGtx/arcgis/rest/services/West_Virginia_CWD_Containment_Area/FeatureServer
- Layer: `CWD Containment Area` (`esriGeometryPolygon`)
- Owner: `bbachman_WVDNR`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
