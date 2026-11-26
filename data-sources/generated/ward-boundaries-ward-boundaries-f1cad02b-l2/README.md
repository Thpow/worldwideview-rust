# Ward Boundaries (Mississauga Data)

WorldWideView Rust data-source package for `arcgis.f1cad02b3a40.l2`.

ArcGIS FeatureServer layer 'Ward Boundaries' from 'Ward Boundaries'. The feature outlines the 11 City Wards / Municipal Electoral Boundaries for the City of Mississauga.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f1cad02b3a40422dac2ea99b59cc36a5
- Service: https://services6.arcgis.com/hM5ymMLbxIyWTjn2/arcgis/rest/services/Ward_Boundaries/FeatureServer
- Layer: `Ward Boundaries` (`esriGeometryPolygon`)
- Owner: `MississaugaData`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
