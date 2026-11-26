# NV Counties

WorldWideView Rust data-source package for `arcgis.dda9a9cfec7e.l0`.

ArcGIS FeatureServer layer 'NV_Counties' from 'NV_Counties'. It is intended to be used as a supplemental map layer representing the county boundaries in Nevada.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=dda9a9cfec7e4df2b2a5bf5a557c5378
- Service: https://services1.arcgis.com/KbxwQRRfWyEYLgp4/arcgis/rest/services/NV_Counties/FeatureServer
- Layer: `NV_Counties` (`esriGeometryPolygon`)
- Owner: `epresley@blm.gov_BLM_EGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
