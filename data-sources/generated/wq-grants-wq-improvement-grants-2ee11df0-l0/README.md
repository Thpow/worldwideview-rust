# WQ Grants — WQ Improvement Grants

WorldWideView Rust data-source package for `arcgis.2ee11df0465d.l0`.

ArcGIS FeatureServer layer 'WQ Improvement Grants' from 'WQ Grants'. ADEQ administers the 319(h) non-point source pollution prevention program. Funds for this program are through the Environmental Protection Agency and a provision in the Clean Water Act {section 319(h)}. This coverage shows spatially where money has been awarded for projects that address nonpoint source pollution prevention in Arizona.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2ee11df0465d422c9a730c0d93d010a8
- Service: https://services.arcgis.com/SzoH1oFM2apCSkx3/arcgis/rest/services/WQ_Grants/FeatureServer
- Layer: `WQ Improvement Grants` (`esriGeometryPoint`)
- Owner: `adeq_gisnp`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
