# AdaptWest Land Facet ridges and peaks simplified — Audubon Washington

WorldWideView Rust data-source package for `arcgis.ac6b0ad7fce6.l26`.

ArcGIS FeatureServer layer 'Audubon Washington' from 'AdaptWest Land Facet ridges and peaks simplified'. This dataset uses Slopes and Peaks (Value=4000) from the AdaptWest Land Facets 100 meter raster dataset. Cells extracted from the original data were converted to polygon and simplified in ArcGIS Pro using the Visvalingam-Whyatt algorithm and with a 180 meter simplification tolerance and 13,500 square meter minimum area. Following that, all polygons

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ac6b0ad7fce6407c9206e214724865b5
- Service: https://services1.arcgis.com/lDFzr3JyGEn5Eymu/arcgis/rest/services/AdaptWest_Land_Facet_ridges_and_peaks_simplified/FeatureServer
- Layer: `Audubon Washington` (`esriGeometryPolygon`)
- Owner: `jon.belak@audubon.org_audubon`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
