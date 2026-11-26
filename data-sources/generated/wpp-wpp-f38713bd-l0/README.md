# WPP

WorldWideView Rust data-source package for `arcgis.f38713bd28ad.l0`.

ArcGIS FeatureServer layer 'WPP' from 'WPP'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f38713bd28ad4fd39ae05ad8592302bf
- Service: https://services.arcgis.com/bL1WyMoaiBW4etad/arcgis/rest/services/WPP/FeatureServer
- Layer: `WPP` (`esriGeometryPolygon`)
- Owner: `edc_admin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
