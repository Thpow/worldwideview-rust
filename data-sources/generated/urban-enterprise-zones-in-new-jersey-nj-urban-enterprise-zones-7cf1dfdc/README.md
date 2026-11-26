# Urban Enterprise Zones in New Jersey — NJ Urban Enterprise Zones

WorldWideView Rust data-source package for `arcgis.7cf1dfdc498a.l0`.

ArcGIS FeatureServer layer 'NJ_Urban_Enterprise_Zones' from 'Urban Enterprise Zones in New Jersey'. The current UEZ boundary data were generated to provide digital spatial representation of New Jersey's Urban Enterprise Zones (UEZ), located statewide, for use in a Geographic Information System (GIS). These data are intended to help businesses and agencies and interested parties determine whether a particular site is located within a UEZ. UEZ's pr

- ArcGIS item: https://www.arcgis.com/home/item.html?id=7cf1dfdc498a4ce499ddd9cb85bc8785
- Service: https://services.arcgis.com/Aur8tCo478N3VovT/arcgis/rest/services/Govt_admin_UEZ_bnd/FeatureServer
- Layer: `NJ_Urban_Enterprise_Zones` (`esriGeometryPolygon`)
- Owner: `NJDCA.GIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
