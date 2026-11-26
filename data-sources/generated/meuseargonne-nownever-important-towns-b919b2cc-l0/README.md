# Meuse Argonne NowNever — Important Towns

WorldWideView Rust data-source package for `arcgis.b919b2cc4534.l0`.

ArcGIS FeatureServer layer 'Important Towns' from 'MeuseArgonne_NowNever'. This interactive map accompanies the learning resource," It’s Now or Never! The Meuse Argonne Offensive." Students explore the phases of the Meuse Argonne Offensive using ArcGIS Online and embedded photographs and primary sources.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b919b2cc45344e989598aa817f327254
- Service: https://services2.arcgis.com/V2PQwgZMTFfgM0Xu/arcgis/rest/services/MeuseArgonne_NowNever/FeatureServer
- Layer: `Important Towns` (`esriGeometryPoint`)
- Owner: `meuse_argonne`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
