# Global Marine Species Patterns (55km)

WorldWideView Rust data-source package for `arcgis.bf2862f403b9.l0`.

ArcGIS FeatureServer layer 'Global_Marine_Species_Patterns_(55km)' from 'Global Marine Species Patterns (55km)'. Global patterns of richness and average rarity for marine species, derived from habitat suitability indices from species distribution models. Cells have been clipped to GADM 3.6 coastline, and grid cells without ocean are not included. 

- ArcGIS item: https://www.arcgis.com/home/item.html?id=bf2862f403b94411ac2428dc9c9bce03
- Service: https://services9.arcgis.com/IkktFdUAcY3WrH25/arcgis/rest/services/Global_Marine_Species_Patterns_(55km)/FeatureServer
- Layer: `Global_Marine_Species_Patterns_(55km)` (`esriGeometryPolygon`)
- Owner: `MOL_LivingAtlasPublisher`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
