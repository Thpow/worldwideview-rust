# NYPD Precincts: NYPD_Precincts

WorldWideView Rust data-source package for `arcgis.a43e266e98c0.l0`.

ArcGIS FeatureServer layer 'NYPD_Precincts' from 'NYPD Precincts'. NYPD police precincts downloaded from NYC open data, April 2018

- ArcGIS item: https://www.arcgis.com/home/item.html?id=a43e266e98c045a0ae1c60b273273a1a
- Service: https://services1.arcgis.com/oOUgp466Coyjcu6V/arcgis/rest/services/NYPD_Precincts/FeatureServer
- Layer: `NYPD_Precincts` (`esriGeometryPolygon`)
- Owner: `dlashell_nycgov`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
