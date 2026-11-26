# GGFT transit — Time Points

WorldWideView Rust data-source package for `arcgis.407d01256f8b.l0`.

ArcGIS FeatureServer layer 'Time Points' from 'GGFT_transit'. GGFT transit routes

- ArcGIS item: https://www.arcgis.com/home/item.html?id=407d01256f8b4e768112c8944c881bde
- Service: https://services6.arcgis.com/Fg3XpDIUTR3JZZES/arcgis/rest/services/GGFT_transit/FeatureServer
- Layer: `Time Points` (`esriGeometryPoint`)
- Owner: `saracounty`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
