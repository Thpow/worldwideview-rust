# Forest Types

WorldWideView Rust data-source package for `arcgis.84ce0130f187.l0`.

ArcGIS FeatureServer layer 'Current_1981_2010' from 'Forest_Types_GDB'. A geodatabase with layers of forest types and potential departures associated with the Tree Atlas, a component of the Forest Ecosystem Atlas. Explore the current forest types and how climate and habitat suitability may depart from current conditions within the eastern United States.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=84ce0130f1874ed882794724fce00dc9
- Service: https://services1.arcgis.com/gGHDlz6USftL5Pau/arcgis/rest/services/Forest_Types_GDB/FeatureServer
- Layer: `Current_1981_2010` (`esriGeometryPolygon`)
- Owner: `USFSNorthResearchStation`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
