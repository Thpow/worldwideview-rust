# Carte IT BRE — sites

WorldWideView Rust data-source package for `arcgis.022210a0e9d5.l0`.

ArcGIS FeatureServer layer 'sites' from 'Carte IT BRE'. :kj

- ArcGIS item: https://www.arcgis.com/home/item.html?id=022210a0e9d549578ce335be229ee8bc
- Service: https://services6.arcgis.com/GchPt65iKnkhPRYZ/arcgis/rest/services/Carte_IT_BRE/FeatureServer
- Layer: `sites` (`esriGeometryPoint`)
- Owner: `matthieu.andre`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
