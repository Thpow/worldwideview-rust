# Recreation Amenities Water Points AppID 0000 — Recreation Amenities Water Points

WorldWideView Rust data-source package for `arcgis.a585fc41392d.l0`.

ArcGIS FeatureServer layer 'Recreation Amenities Water Points' from 'Recreation Amenities Water Points AppID_0000'. Recreational Amenities associated with water such as boat launches, municipal docks, beaches, and splash pads as mentioned on the COKL website. Data also exist under RECREATION_AMENITIES as polygon layer with the respective outline of the feature. No updating process scheduled. Some data needs to be verified as mentioned in the GISREVIEWNOTE.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a585fc41392d4e4d925bd63978d1cb4e
- Service: https://services3.arcgis.com/RQBDTPtsbT0jebs7/arcgis/rest/services/Recreation_Amenities_Water_Points_AGOL/FeatureServer
- Layer: `Recreation Amenities Water Points` (`esriGeometryPoint`)
- Owner: `ckl_agol_admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
