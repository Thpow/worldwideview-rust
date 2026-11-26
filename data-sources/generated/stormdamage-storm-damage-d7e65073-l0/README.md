# StormDamage: Storm Damage

WorldWideView Rust data-source package for `arcgis.d7e65073f723.l0`.

ArcGIS FeatureServer layer 'Storm Damage' from 'StormDamage'. This data is to track damage cause by hurricanes and tropical storms.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d7e65073f723433f905a02b538ef57db
- Service: https://services.arcgis.com/5iWzb1srkjPDXmpL/arcgis/rest/services/StormDamage/FeatureServer
- Layer: `Storm Damage` (`esriGeometryPoint`)
- Owner: `jcenteno`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
