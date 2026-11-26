# Hotspot 2024

WorldWideView Rust data-source package for `arcgis.1bfeecb5fdef.l0`.

ArcGIS FeatureServer layer 'Hotspot_2024' from 'From Conflict to State Collapse and Displacement_ A GIS Approach for Syria _2011_2024__WFL1'. This map shows where conflict was most intense in Syria and how it relates to internal displacement from 2011 to 2024. It highlights conflict hotspots, IDPs, PiN, and humanitarian needs to explain why people were forced to move.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=1bfeecb5fdef4018832b36ed19d56706
- Service: https://services3.arcgis.com/iuNbZYJOrAYBrPyC/arcgis/rest/services/From_Conflict_to_State_Collapse_and_Displacement__A_GIS_Approach_for_Syria__2011_2024__WFL1/FeatureServer
- Layer: `Hotspot_2024` (`esriGeometryPoint`)
- Owner: `gapost02_TuftsGIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
