# Reusablestudieslist

WorldWideView Rust data-source package for `arcgis.f1b5a028b91d.l0`.

ArcGIS FeatureServer layer 'REUSABLESTUDIESLIST' from 'REUSABLESTUDIESLIST'. This layer compiles information on Biology, Chemistry, Physics, and Social Sciences research on over 50 topical and timely research themes addressing BOEM's most pressing offshore energy and minerals information needs. It's purpose is to make ESP research more accessible for researchers and the public.

- ArcGIS item: https://www.arcgis.com/home/item.html?id=f1b5a028b91d4cb1af0e0dd3ad86f441
- Service: https://services7.arcgis.com/G5Ma95RzqJRPKsWL/arcgis/rest/services/REUSABLESTUDIESLIST/FeatureServer
- Layer: `REUSABLESTUDIESLIST` (`esriGeometryPolygon`)
- Owner: `BOEM_geoESPIS`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
