# Younger Dryas Moraine Ridges

WorldWideView Rust data-source package for `arcgis.751fd704720b.l0`.

ArcGIS FeatureServer layer 'YoungerDryas_Moraine_Ridges' from 'YoungerDryas_Moraine_Ridges'. This shapefile includes moraine ridges deposited at the terminus of glaciers during the Younger Dryas (Loch Lomond Stadial) in Britain. These moraines provide evidence of the extent of glaciation durnig this time (12,900 to 11,700 years ago). 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=751fd704720b4adaae6d3eb64ed2d5d7
- Service: https://services5.arcgis.com/AfAsr0V4hHFWm0h5/arcgis/rest/services/YoungerDryas_Moraine_Ridges/FeatureServer
- Layer: `YoungerDryas_Moraine_Ridges` (`esriGeometryPolyline`)
- Owner: `Bethan.Davies`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
