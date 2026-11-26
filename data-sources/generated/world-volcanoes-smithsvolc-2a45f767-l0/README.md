# World Volcanoes — SmithsVolc

WorldWideView Rust data-source package for `arcgis.2a45f767a6e5.l0`.

ArcGIS FeatureServer layer 'SmithsVolc' from 'World_Volcanoes'. World Volcanoes as reported in the Smithsonian institution Global Volcanism Program "Volcanoes of the World" publication.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=2a45f767a6e549bfbe5bf638681f1fac
- Service: https://services.arcgis.com/BG6nSlhZSAWtExvp/arcgis/rest/services/World_Volcanoes/FeatureServer
- Layer: `SmithsVolc` (`esriGeometryPoint`)
- Owner: `EarthScienceAtlas`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
