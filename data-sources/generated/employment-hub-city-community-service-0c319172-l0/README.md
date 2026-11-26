# Employment Hub — CITY Community Service

WorldWideView Rust data-source package for `arcgis.0c3191729890.l0`.

ArcGIS FeatureServer layer 'CITY_COMMUNITY_SERVICE' from 'Employment_Hub'. In this model amenities are classified under the following headings: Attractions, Community Centre, Court, Defibrillator, Health Clinic, Hospital, Internet Access, Library, Place of Worship, Post Secondary, Private School, Public School, Separate School, Skate Parks, Social Dev Ctr, Visitor Info. Name, address, location information and homepage inf

- ArcGIS item: https://www.arcgis.com/home/item.html?id=0c31917298904dcb86de79892a9e540e
- Service: https://services1.arcgis.com/AVP60cs0Q9PEA8rH/arcgis/rest/services/Employment_Hub/FeatureServer
- Layer: `CITY_COMMUNITY_SERVICE` (`esriGeometryPoint`)
- Owner: `calgary.ca`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
