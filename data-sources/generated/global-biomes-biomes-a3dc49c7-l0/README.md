# Global Biomes: Biomes

WorldWideView Rust data-source package for `arcgis.a3dc49c791ed.l0`.

ArcGIS FeatureServer layer 'Biomes' from 'Global Biomes'. Global biomes describes climate and biologically similar areas useful for understanding large areas of the world that share a large majority of their species, dynamics, and environmental conditions.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a3dc49c791ed431dbf1e1d990c4cc417
- Service: https://services.arcgis.com/BG6nSlhZSAWtExvp/arcgis/rest/services/GlobalBiomes/FeatureServer
- Layer: `Biomes` (`esriGeometryPolygon`)
- Owner: `Esri_GeoInquiry_EnvScience`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
