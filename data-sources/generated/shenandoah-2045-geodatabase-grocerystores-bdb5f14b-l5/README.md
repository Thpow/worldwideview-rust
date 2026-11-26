# Shenandoah 2045 Geodatabase — Grocery Stores

WorldWideView Rust data-source package for `arcgis.bdb5f14b902d.l5`.

ArcGIS FeatureServer layer 'GroceryStores' from 'Shenandoah 2045 Geodatabase'. File geodatabase of files associated with Official Maps from the fourth comprehensive plan of Shenandoah County, Virginia: Shenandoah 2045: A Future Together. Read the plan at: shenandoahcountyva.us/future

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bdb5f14b902d4311804a02dd8e622b46
- Service: https://services3.arcgis.com/Go03KwgyEiqQLKju/arcgis/rest/services/Shenandoah_2045_Geodatabase/FeatureServer
- Layer: `GroceryStores` (`esriGeometryPoint`)
- Owner: `Tyler_ShenCoGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
