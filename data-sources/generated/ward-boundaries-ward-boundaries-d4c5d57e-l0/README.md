# Ward Boundaries: Ward Boundaries

WorldWideView Rust data-source package for `arcgis.d4c5d57e4327.l0`.

ArcGIS FeatureServer layer 'Ward Boundaries' from 'Ward Boundaries'. Ward Boundaries determine the geographical area which each elected Councillor represents.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d4c5d57e4327400890bac0e15cc28f53
- Service: https://services1.arcgis.com/AVP60cs0Q9PEA8rH/arcgis/rest/services/Ward_Boundaries/FeatureServer
- Layer: `Ward Boundaries` (`esriGeometryPolygon`)
- Owner: `calgary.ca`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
