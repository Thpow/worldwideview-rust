# Smoke Free Map — Smoke Free GEO

WorldWideView Rust data-source package for `arcgis.482d7c933bca.l0`.

ArcGIS FeatureServer layer 'SmokeFreeGEO' from 'SmokeFreeMap'.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=482d7c933bca42219f731db54ec82355
- Service: https://services8.arcgis.com/RsZK21QV3zr5Zqod/arcgis/rest/services/SmokeFreeMap/FeatureServer
- Layer: `SmokeFreeGEO` (`esriGeometryPoint`)
- Owner: `LTDHD108`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
