# Communications in Costume — Major Cities500k

WorldWideView Rust data-source package for `arcgis.72ce590e84e8.l1`.

ArcGIS FeatureServer layer 'MajorCities500k' from 'Communications in Costume_WFL1'. A map of communication towers across the US that are disguised as another object.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=72ce590e84e847c0ac42be9eb0a0373f
- Service: https://services7.arcgis.com/1x8IVtKt1T1E1l4Q/arcgis/rest/services/Communications_in_Costume_WFL1/FeatureServer
- Layer: `MajorCities500k` (`esriGeometryPoint`)
- Owner: `gisilsr`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
