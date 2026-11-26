# Microhabitat point

WorldWideView Rust data-source package for `arcgis.25c17d9affc5.l0`.

ArcGIS FeatureServer layer 'Microhabitat point' from 'Nature Park Baseline Habitats'. Explore the habitat areas, lines and microhabitats mapped by Nature Park settings. Layers included are Habitat microhabitat, Habitat line, and Habitat area.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=25c17d9affc54c438204c46186ef2409
- Service: https://services-eu1.arcgis.com/N7YlixcRxR5tv3qH/arcgis/rest/services/Atlas_Habitats/FeatureServer
- Layer: `Microhabitat point` (`esriGeometryPoint`)
- Owner: `dfeadmin`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
