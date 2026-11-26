# Public Schools (jcraigmile wyco)

WorldWideView Rust data-source package for `arcgis.843c521f3dbe.l0`.

ArcGIS FeatureServer layer 'PublicSchools' from 'PublicSchools'. Dataset prepared for Wyoming County Emergency Services to inventory infrastructure and assess damages in the event of a natural disaster.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=843c521f3dbe4ee89e882302cb2f89bd
- Service: https://services3.arcgis.com/Sq7KUOgahdDkqoAp/arcgis/rest/services/PublicSchools/FeatureServer
- Layer: `PublicSchools` (`esriGeometryPoint`)
- Owner: `jcraigmile_wyco`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
