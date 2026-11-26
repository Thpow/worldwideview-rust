# SC-DMAP Maritime Areas

WorldWideView Rust data-source package for `arcgis.d63eddb37104.l3`.

ArcGIS FeatureServer layer 'SC_DMAP_Maritime_Areas' from 'Draft SC-DMAP Maritime Areas'. This dataset is the geographical area of the Draft South Coast DMAP (Designated Maritime Area Plan) Maritime Areas. It was published for public consultation, by the Department of the Environment, Climate and Communications in May 2024. The draft SC-DMAP identifies four proposed Maritime Areas off the South Coast within which fixed offshore wind far

- ArcGIS item: https://www.arcgis.com/home/item.html?id=d63eddb37104455eb14133300660195e
- Service: https://services8.arcgis.com/EvJy3pEuIRm5zvqd/arcgis/rest/services/Draft_DMAP_Maritime_Areas/FeatureServer
- Layer: `SC_DMAP_Maritime_Areas` (`esriGeometryPolygon`)
- Owner: `Kellie.Heney_MarineInstitute`
- Runtime contract: `plugin.json`
- Format adapter: `arcgis-json`
- License/terms: see the upstream ArcGIS item and service metadata

This generated directory is repo-ready. It can be split or copied into its own
private git repository and cloned under `data-sources/`; WorldWideView Rust
loads any directory containing `plugin.json` through `WWV_DATA_SOURCE_DIRS`.
Re-run `tools/harvest_arcgis_sources.py` in the monorepo to refresh generated
metadata and query settings when upstream services change.
