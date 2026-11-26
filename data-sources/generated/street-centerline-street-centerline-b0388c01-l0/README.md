# Street Centerline: Street Centerline

WorldWideView Rust data-source package for `arcgis.b0388c018701.l0`.

ArcGIS FeatureServer layer 'Street Centerline' from 'Street Centerline'. Street centerline data containing address ranges, maintenance responsibility, road classification, speed limits, and more. (Line)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b0388c01870149c3987790659ac0b37f
- Service: https://services1.arcgis.com/Mg7DLdfYcSWIaDnu/arcgis/rest/services/Street_Centerline/FeatureServer
- Layer: `Street Centerline` (`esriGeometryPolyline`)
- Owner: `gis_lfucg`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
