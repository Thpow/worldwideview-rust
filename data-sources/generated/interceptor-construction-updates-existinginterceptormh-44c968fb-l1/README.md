# Interceptor Construction Updates — Existing Interceptor MH

WorldWideView Rust data-source package for `arcgis.44c968fb8c02.l1`.

ArcGIS FeatureServer layer 'ExistingInterceptorMH' from 'Interceptor Construction Updates'. Feature layer including proposed access shaft locations, existing interceptor manholes, and existing interceptor sewer segments.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=44c968fb8c024673a70d5302adf45a30
- Service: https://services5.arcgis.com/tH1j0ErvAo6IVI7r/arcgis/rest/services/Interceptor_Construction_Updates/FeatureServer
- Layer: `ExistingInterceptorMH` (`esriGeometryPoint`)
- Owner: `josh_conrad`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
