# Pitkin Master Map — Cardholders

WorldWideView Rust data-source package for `arcgis.48b4530a97ec.l1`.

ArcGIS FeatureServer layer 'Cardholders' from 'Pitkin_Master_Map_WFL1'. Points, boundaries, transportation, and sociodemographic layer groups for the Pitkin County Library Strategic Planning StoryMap

- ArcGIS item: https://www.arcgis.com/home/item.html?id=48b4530a97ec4affbdf18642cb3dd068
- Service: https://services9.arcgis.com/8SGajZCWbDd6E0O0/arcgis/rest/services/Pitkin_Master_Map_WFL1/FeatureServer
- Layer: `Cardholders` (`esriGeometryPoint`)
- Owner: `WilderResearch`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
