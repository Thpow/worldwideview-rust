# Ten Thousands ALL Summary

WorldWideView Rust data-source package for `arcgis.eee22bf3543d.l0`.

ArcGIS FeatureServer layer 'TenThousands_ALL_Summary' from 'TenThousands_ALL_Summary'. USA divided into ~10,000 person polygons, with AG Church (2024) and Protestant Church (2023) estimates. Each polygon assigned to an AG USA District

- ArcGIS item: https://www.arcgis.com/home/item.html?id=eee22bf3543d4086a687a226879a6008
- Service: https://services5.arcgis.com/V786FT3XLu62GlQE/arcgis/rest/services/TenThousands_ALL_Summary/FeatureServer
- Layer: `TenThousands_ALL_Summary` (`esriGeometryPolygon`)
- Owner: `jfisher_CMN`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
