# TAAGs: TAAGs

WorldWideView Rust data-source package for `arcgis.f398d3525c5c.l0`.

ArcGIS FeatureServer layer 'TAAGs' from 'TAAGs'. The areas were produced to assist in strategic decision making and tactical action by illustrating where conditions are favorable for crime to occur. These areas were created using aggregated counts of crime, arrest, calls and indicators of crime; such as Gang Members, Parolees, and Known offenders, etc.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f398d3525c5c48e68c5804decec260e1
- Service: https://services1.arcgis.com/In9TiV3Fv4nmmrag/arcgis/rest/services/TAAGs/FeatureServer
- Layer: `TAAGs` (`esriGeometryPolygon`)
- Owner: `dwight.beaty_DPDCAU`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
