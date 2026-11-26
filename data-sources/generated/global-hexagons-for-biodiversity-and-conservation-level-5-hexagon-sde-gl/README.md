# Global Hexagons for Biodiversity and Conservation (Level 5)

WorldWideView Rust data-source package for `arcgis.f2d9a0d8adf7.l0`.

ArcGIS FeatureServer layer 'hexagon.sde.global_hex_r5_biodiversity_conservation_a' from 'Global Hexagons for Biodiversity and Conservation (Level 5)'. Terrestrial and marine data related to conservation and biodiversity summarized into multiscale H3 hexagons from multiple sources but summarized by Esri. Level 5 represents an area of approximately 253 sq km. (Retiring)

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f2d9a0d8adf74d07b20d829e0014a0a0
- Service: https://services.arcgis.com/P3ePLMYs2RVChkJx/arcgis/rest/services/Global_Hexagons_Biodiversity_and_Conservation_Level_5/FeatureServer
- Layer: `hexagon.sde.global_hex_r5_biodiversity_conservation_a` (`esriGeometryPolygon`)
- Owner: `esri_environment`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
