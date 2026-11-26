# SAL ALEAS — ALEAS Points 2019

WorldWideView Rust data-source package for `arcgis.14f2717b46b8.l1`.

ArcGIS FeatureServer layer 'ALEAS_POINTS_2019' from 'SAL_ALEAS'. Couches d'informations géographiques sur les aléas naturels au Nunavik. Geographic layer about natural hazards in Nunavik. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=14f2717b46b84aa39ee994e8c4c5fe32
- Service: https://services2.arcgis.com/RkhyeW7cqOfSjlQG/arcgis/rest/services/SAL_ALEAS/FeatureServer
- Layer: `ALEAS_POINTS_2019` (`esriGeometryPoint`)
- Owner: `CEN.AGOL_ulaval`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
