# USFS Fire Closures (Area) — Region6 Fire Closure Point

WorldWideView Rust data-source package for `arcgis.27a46423cbb2.l0`.

ArcGIS FeatureServer layer 'Region6FireClosurePoint' from 'USFS Fire Closures (Area)'. Includes US Forest Service Fire-Related Closures. In Oregon this includes the Rogue River-Siskiyou, Umpqua, Fremont-Winema, and Wallowa-Whitman National Forests.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=27a46423cbb24673a960149547363f05
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/R06_FireClosureOrders_PublicView/FeatureServer
- Layer: `Region6FireClosurePoint` (`esriGeometryPoint`)
- Owner: `Oregon_OEM`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
