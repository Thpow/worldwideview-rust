# SH SLR — Shediac SLR Dec2016

WorldWideView Rust data-source package for `arcgis.cc90deb85338.l1`.

ArcGIS FeatureServer layer 'Shediac_SLR_Dec2016' from 'SH_SLR'. Shediac sea-level rise layer.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=cc90deb8533846038049048145f99ef8
- Service: https://services2.arcgis.com/EFg39h3DBNzpxORa/arcgis/rest/services/SH_SLR/FeatureServer
- Layer: `Shediac_SLR_Dec2016` (`esriGeometryPolygon`)
- Owner: `diego_NBSE`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
