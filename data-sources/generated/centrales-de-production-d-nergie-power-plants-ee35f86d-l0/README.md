# Centrales de production d'énergie — Power Plants

WorldWideView Rust data-source package for `arcgis.ee35f86d6103.l0`.

ArcGIS FeatureServer layer 'Power Plants' from 'Centrales de production d'énergie'. This layer contains over 28,000 power plant locations in 164 countries around the globe.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=ee35f86d61034761ba133bdc77236537
- Service: https://services1.arcgis.com/4yjifSiIG17X0gW4/arcgis/rest/services/PowerPlants_WorldResourcesInstitute/FeatureServer
- Layer: `Power Plants` (`esriGeometryPoint`)
- Owner: `depremarc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
