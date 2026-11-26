# Beaubassin West sea-level rise layer

WorldWideView Rust data-source package for `arcgis.637b7448eccc.l1`.

ArcGIS FeatureServer layer 'BW_SLR' from 'BW_SLR'. Beaubassin West sea-level rise layer.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=637b7448eccc43cf8539f455ccebf6fb
- Service: https://services2.arcgis.com/EFg39h3DBNzpxORa/arcgis/rest/services/BW_SLR/FeatureServer
- Layer: `BW_SLR` (`esriGeometryPolygon`)
- Owner: `diego_NBSE`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
