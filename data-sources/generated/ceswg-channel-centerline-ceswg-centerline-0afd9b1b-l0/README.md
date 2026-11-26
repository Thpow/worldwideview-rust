# CESWG Channel Centerline — CESWG Centerline

WorldWideView Rust data-source package for `arcgis.0afd9b1bca46.l0`.

ArcGIS FeatureServer layer 'CESWG Centerline' from 'CESWG Channel Centerline'. The CESWG Channel Centerline feature service is managed by the Waterways Management Section (WMS). The layers geometry is identical to the National Channel Framework (NCF), but includes additional attributes for symbolizing by project, channel, draft and authorized depth.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0afd9b1bca46400cb160177b6ede6c0d
- Service: https://services2.arcgis.com/Lyb3EnSIm9Hcc5Fv/arcgis/rest/services/CESWG_Channel_Centerline/FeatureServer
- Layer: `CESWG Centerline` (`esriGeometryPolyline`)
- Owner: `ceswg-od`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
