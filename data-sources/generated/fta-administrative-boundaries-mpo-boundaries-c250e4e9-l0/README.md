# FTA Administrative Boundaries — MPO Boundaries

WorldWideView Rust data-source package for `arcgis.c250e4e9445f.l0`.

ArcGIS FeatureServer layer 'MPO Boundaries' from 'FTA Administrative Boundaries'. Comprehensive US dataset of administrative boundaries used for Federal Transit Administration programs, including Urbanized Areas based on 2010 and 2020 census data and MPO boundaries.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=c250e4e9445f422293c64941f697ae0f
- Service: https://services.arcgis.com/xOi1kZaI0eWDREZv/arcgis/rest/services/FTA_Administrative_Boundaries/FeatureServer
- Layer: `MPO Boundaries` (`esriGeometryPolygon`)
- Owner: `USDOT_FTA`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
