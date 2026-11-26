# Pollution — Air Quality Diffusion Tubes

WorldWideView Rust data-source package for `arcgis.b71bac037829.l0`.

ArcGIS FeatureServer layer 'Air Quality Diffusion Tubes' from 'Pollution'. Layer showing the Smoke control Areas, Air Quality Management Areas and Air Quality Monitoring locations across Fife.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=b71bac0378294339b9272cdf7148e80f
- Service: https://services-eu1.arcgis.com/PDjKizfiWWTgpUeI/arcgis/rest/services/Pollution_ver1/FeatureServer
- Layer: `Air Quality Diffusion Tubes` (`esriGeometryPoint`)
- Owner: `chrismcmenemy_fc`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
