# Buenos Aires Embassy — US Embassy

WorldWideView Rust data-source package for `arcgis.55317bf47155.l1`.

ArcGIS FeatureServer layer 'US Embassy' from 'Buenos_Aires_Embassy_WFL1'. Best locations for a new US embassy in Buenos Aires, Argentina.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=55317bf4715543978a0bedb0ac656f32
- Service: https://services3.arcgis.com/o98K21Ga5N91Ugjw/arcgis/rest/services/Buenos_Aires_Embassy_WFL1/FeatureServer
- Layer: `US Embassy` (`esriGeometryPoint`)
- Owner: `mpiotro1_ksugis`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
