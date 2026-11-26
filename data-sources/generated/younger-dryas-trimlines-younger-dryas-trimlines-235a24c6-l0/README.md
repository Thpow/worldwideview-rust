# Younger Dryas Trimlines

WorldWideView Rust data-source package for `arcgis.235a24c6e2b0.l0`.

ArcGIS FeatureServer layer 'Younger_Dryas_Trimlines' from 'Younger_Dryas_Trimlines'. This shapefile includes trimlines that formed during the Younger Dryas glaciation (Loch Lomond Stadial) in Britain. These trimlines provide evidence of the extent of glaciation during this time (12,900 to 11,700 years ago). 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=235a24c6e2b04b49b009e945c837a23c
- Service: https://services5.arcgis.com/AfAsr0V4hHFWm0h5/arcgis/rest/services/Younger_Dryas_Trimlines/FeatureServer
- Layer: `Younger_Dryas_Trimlines` (`esriGeometryPolyline`)
- Owner: `Bethan.Davies`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
